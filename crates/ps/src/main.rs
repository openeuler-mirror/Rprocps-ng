//! ps 命令入口点
//!
//! 本模块实现 ps 命令的入口逻辑，负责：
//! - 解析命令行参数（支持 BSD/UNIX/GNU 三种风格）
//! - 处理特殊选项（--help、-V/--version、L）
//! - 构建运行时配置
//! - 启动运行器执行主逻辑
//! - 处理错误并返回正确的退出码
//!
//! # 退出码
//!
//! 与上游 procps-ng ps 保持一致：
//! - 0: 成功
//! - 1: 一般错误（如无效 PID、无效用户等）
//! - 2: 参数错误（如无效选项、选项冲突等）
//!
//! # 示例
//!
//! ```bash
//! # 显示所有进程
//! ps -e
//! ps aux
//!
//! # 显示指定 PID 的进程
//! ps -p 1,2,3
//!
//! # 自定义输出格式
//! ps -o pid,comm,args
//!
//! # 显示帮助
//! ps --help
//! ps --help simple
//! ```

use std::process::ExitCode;

use ps::formatter::Formatter;
use ps::{cli, Config, Runner};


/// 最大进程数限制,防止内存耗尽
const MAX_PROCESSES: usize = 100_000;

/// ps 命令入口函数
///
/// 执行流程：
/// 1. 解析命令行参数
/// 2. 处理 --help 选项（显示帮助信息并退出）
/// 3. 处理 -V/--version 选项（显示版本信息并退出）
/// 4. 处理 L 选项（显示格式说明符列表并退出）
/// 5. 处理 --schema-version 选项（显示Schema定义并退出）
/// 6. 检测结构化输出参数冲突
/// 7. 构建运行时配置
/// 8. 创建并运行 Runner
/// 9. 处理错误并返回退出码
fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli_args = cli::parse();

    // 1.1 初始化容器感知功能
    // 在工具启动时读取环境变量并设置全局标志
    libproc::init_container_awareness();
    
    // 如果用户显式指定了包含容器相关字段的输出格式或过滤条件,则自动启用容器感知
    let has_container_output = {
        let fmt = cli_args.format.as_deref().unwrap_or("").to_lowercase();
        let fmt_preload = cli_args.format_preload.as_deref().unwrap_or("").to_lowercase();
        fmt.contains("ctid") || fmt.contains("pod") || fmt.contains("namespace") ||
        fmt_preload.contains("ctid") || fmt_preload.contains("pod") || fmt_preload.contains("namespace")
    };
    
    if has_container_output || !cli_args.container.is_empty() || !cli_args.pod.is_empty() || !cli_args.namespace_filter.is_empty() {
        libproc::enable_container_aware();
    }

    // 如果用户显式指定了 --no-container,禁用容器感知功能
    if cli_args.no_container {
        libproc::disable_container_aware();
    }

    // 2. 处理 --help 选项
    if let Some(section) = &cli_args.help {
        if section.is_empty() {
            cli::print_help(None);
        } else {
            cli::print_help(Some(section));
        }
        return ExitCode::SUCCESS;
    }

    // 3. 处理 -V/--version 选项
    if cli_args.version {
        cli::print_version();
        return ExitCode::SUCCESS;
    }

    // 4. 处理 L 选项（显示格式说明符）
    if cli_args.show_format_specifiers {
        cli::print_format_specifiers();
        return ExitCode::SUCCESS;
    }

    // 5. 处理 --schema-version 选项
    if cli_args.schema_version {
        print_schema_version();
        return ExitCode::SUCCESS;
    }

    // 6. 检测结构化输出参数冲突
    // clap已经通过conflicts_with确保--json和--yaml互斥
    // 这里只需要检查--pretty是否在没有--json时使用
    if cli_args.pretty && !cli_args.json {
        eprintln!("Error: --pretty requires --json");
        cli::print_error_usage();
        return ExitCode::from(2);
    }

    // 7. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{}", e);
            cli::print_error_usage();
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 8. 判断是否使用结构化输出
    if cli_args.json || cli_args.yaml {
        // 使用结构化输出
        match run_structured(&config, cli_args.json, cli_args.pretty) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1), // 没有匹配的进程
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::from(2) // 序列化失败
            }
        }
    } else {
        // 使用传统文本输出
        let runner = Runner::new(config);
        match runner.run() {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1), // 没有匹配的进程
            Err(e) => {
                eprintln!("{}", e);
                cli::print_error_usage();
                ExitCode::from(e.exit_code() as u8)
            }
        }
    }
}

/// 打印Schema版本和定义
fn print_schema_version() {
    use libproc::ProcessInfo;
    use libproc::schema::DataSchema;
    
    let schema = ProcessInfo::schema_definition();
    match serde_json::to_string_pretty(&schema) {
        Ok(json) => println!("{}", json),
        Err(e) => {
            eprintln!("Error: Failed to serialize schema: {}", e);
            std::process::exit(2);
        }
    }
}

/// 运行结构化输出模式
fn run_structured(config: &Config, is_json: bool, pretty: bool) -> Result<bool, String> {
    
    // 记录开始时间
    let start_time = std::time::Instant::now();
    
    // 采集进程数据（复用Runner的逻辑）
    let collector = ps::collector::Collector::new();
    let processes = if !config.selection.pids.is_empty() && config.selection.quick_mode {
        collector.collect_pids(&config.selection.pids)
    } else {
        collector.collect_all()
    }
    .map_err(|e| format!("Failed to collect processes: {}", e))?;
    
    // 处理线程显示
    let processes = if config.threads.threads_as_processes {
        process_threads(&collector, processes, config)?
    } else {
        processes
    };
    
    // 筛选进程
    let selector = ps::selector::Selector::new(config.selection.clone());
    let mut processes = selector.select(processes);
    
    // 检查是否有匹配的进程
    let has_list_selection = has_list_selection(config);
    let no_matches = processes.is_empty();
    
    // 在选择之后追加线程
    if config.threads.show_threads && !config.threads.threads_as_processes {
        processes = process_threads(&collector, processes, config)?;
    }
    
    // 排序进程
    let sorter = ps::sorter::Sorter::new(config.sort.keys.clone());
    sorter.sort(&mut processes);
    
    // 计算采集耗时（保留以便将来分析或调试，目前不输出到 JSON）
    let _duration_ms = start_time.elapsed().as_millis() as u64;
    
    // 检查进程数是否超过限制
    let total_processes = processes.len();
    let mut anomalies = Vec::new();
    
    if total_processes > MAX_PROCESSES {
        // 超过限制,截断进程列表
        processes.truncate(MAX_PROCESSES);
        anomalies.push(format!(
            "Process count ({}) exceeded MAX_PROCESSES limit ({}), output truncated to first {} processes",
            total_processes, MAX_PROCESSES, MAX_PROCESSES
        ));
    }
    
    // 计算实际列宽
    let formatter = Formatter::new(config.format.clone(), config.output.clone())
        .map_err(|e| format!("Failed to initialize formatter: {}", e))?;
    let widths = formatter.calculate_widths(&processes);

    // 获取表头
    let header_line = formatter.format_header(&widths);
    let _headers: Vec<String> = header_line
        .split_whitespace()
        .map(|s: &str| s.to_string())
        .collect();

    // 根据用户要求，直接输出纯值的进程数据数组，丢弃外层对象和键名
    // 并在输出的第一行加上表头数组 (动态计算与文本输出一致的表头)
    let result = if is_json {
        let mut output_rows = Vec::with_capacity(processes.len());
        
        // 生成表头数组
        let headers: Vec<String> = formatter.columns().iter().map(|col: &ps::formatter::Column| col.display_header().to_string()).collect();
        
        for p in &processes {
            let mut row = Vec::with_capacity(formatter.columns().len());
            for (i, column) in formatter.columns().iter().enumerate() {
                // 如果宽度计算为 0，意味着不受限；如果是有限宽度，需要截断
                let max_width = widths.get(i).copied().unwrap_or(column.width);
                let value = formatter.format_field_truncated(p, &column.specifier, max_width);
                // 尝试将数字字符串解析为真正的数字类型以保持 JSON 类型正确，否则保留字符串
                if let Ok(num) = value.parse::<i64>() {
                    row.push(serde_json::json!(num));
                } else if let Ok(num) = value.parse::<f64>() {
                    row.push(serde_json::json!(num));
                } else {
                    row.push(serde_json::json!(value));
                }
            }
            output_rows.push(serde_json::json!(row));
        }

        let sys_meta = libproc::schema::collect_system_metadata();

        #[derive(serde::Serialize)]
        struct SchemaInfo {
            name: &'static str,
            version: &'static str,
        }

        #[derive(serde::Serialize)]
        struct MetadataInfo {
            hostname: String,
            kernel_version: String,
            architecture: String,
            execution_time_ms: u64,
        }

        #[derive(serde::Serialize)]
        struct DataInfo {
            headers: Vec<String>,
            rows: Vec<serde_json::Value>,
        }

        #[derive(serde::Serialize)]
        struct OutputJson {
            schema: SchemaInfo,
            metadata: MetadataInfo,
            data: DataInfo,
        }

        let final_json = OutputJson {
            schema: SchemaInfo {
                name: "process_list",
                version: "1.0.0",
            },
            metadata: MetadataInfo {
                hostname: sys_meta.hostname,
                kernel_version: sys_meta.kernel_version,
                architecture: sys_meta.architecture,
                execution_time_ms: _duration_ms,
            },
            data: DataInfo {
                headers,
                rows: output_rows,
            },
        };

        if pretty {
            serde_json::to_string_pretty(&final_json)
        } else {
            serde_json::to_string(&final_json)
        }
        .map_err(|e| format!("JSON serialization failed: {}", e))
    } else {
        Err("YAML output is disabled to reduce binary size. Please use --json instead.".to_string())
    };
    
    match result {
        Ok(s) => {
            println!("{}", s);
            Ok(!(has_list_selection && no_matches))
        }
        Err(e) => Err(e),
    }
}

/// 处理线程显示
fn process_threads(
    collector: &ps::collector::Collector,
    processes: Vec<ps::types::ProcessInfo>,
    config: &Config,
) -> Result<Vec<ps::types::ProcessInfo>, String> {
    if !config.threads.show_threads && !config.threads.threads_as_processes {
        return Ok(processes);
    }
    
    let mut result = Vec::new();
    
    for process in processes {
        if config.threads.threads_as_processes {
            if let Ok(threads) = collector.collect_threads(process.pid) {
                result.extend(threads);
            } else {
                result.push(process);
            }
        } else if config.threads.show_threads {
            let mut main_process = process.clone();
            main_process.hide_stat = true;
            result.push(main_process);
            
            let mut placeholder = process.clone();
            placeholder.is_thread = true;
            placeholder.lwp = Some(process.pid);
            placeholder.cpu_time = 0;
            placeholder.hide_pid = true;
            placeholder.hide_tty = true;
            placeholder.hide_command = true;
            result.push(placeholder);
            
            if let Ok(threads) = collector.collect_threads(process.pid) {
                for mut thread in threads {
                    if thread.is_thread {
                        thread.hide_pid = true;
                        thread.hide_tty = true;
                        thread.hide_command = true;
                        result.push(thread);
                    }
                }
            }
        } else {
            result.push(process);
        }
    }
    
    Ok(result)
}

/// 检查是否有列表选择条件
fn has_list_selection(config: &Config) -> bool {
    !config.selection.pids.is_empty()
        || !config.selection.ppids.is_empty()
        || !config.selection.effective_users.is_empty()
        || !config.selection.real_users.is_empty()
        || !config.selection.effective_groups.is_empty()
        || !config.selection.real_groups.is_empty()
        || !config.selection.ttys.is_empty()
        || !config.selection.commands.is_empty()
        || !config.selection.sids.is_empty()
}
