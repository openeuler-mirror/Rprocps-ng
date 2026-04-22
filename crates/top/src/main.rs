//! top 命令入口点
//!
//! 本模块实现 top 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-O、-h、-V、--schema-version）
//! - 启动运行器
//! - 支持结构化输出（JSON/YAML）

use std::process::ExitCode;

use top::{cli, Config, Runner};

fn main() -> ExitCode {
    let cli_result = cli::parse();

    // 初始化容器感知功能
    // 在工具启动时读取环境变量并设置全局标志
    libproc::init_container_awareness();
    
    // 优先处理显式启用的命令行参数
    if cli_result.show_container_id || cli_result.show_pod_name || cli_result.show_namespace {
        libproc::enable_container_aware();
    }

    // 如果用户显式指定了 --no-container,禁用容器感知功能
    if cli_result.no_container {
        libproc::disable_container_aware();
    }

    // 处理 -h/--help 选项：显示帮助信息并退出
    if cli_result.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 处理 -O 选项：列出所有字段名并退出
    if cli_result.list_fields {
        cli::print_field_names();
        return ExitCode::SUCCESS;
    }

    // 处理 --schema-version 选项：显示Schema定义并退出
    if cli_result.schema_version {
        print_schema_version();
        return ExitCode::SUCCESS;
    }

    // 构建配置
    let config = match Config::from_cli(&cli_result) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 判断是否使用结构化输出
    if cli_result.json || cli_result.yaml {
        // 结构化输出模式（仅支持批处理模式）
        if !cli_result.batch {
            eprintln!("Error: Structured output (--json/--yaml) requires batch mode (-b)");
            return ExitCode::from(1);
        }
        
        match run_structured(&config, &cli_result) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::from(2) // 序列化失败
            }
        }
    } else {
        // 传统模式（交互式或批处理）
        let mut runner = Runner::new(config);
        let exit_code = runner.run();
        ExitCode::from(exit_code as u8)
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
fn run_structured(config: &Config, cli: &cli::Cli) -> Result<(), String> {
    use top::collector::SystemCollector;
    
    // 记录开始时间
    let start_time = std::time::Instant::now();
    
    // 创建采集器
    let mut collector = SystemCollector::new();
    
    // 对于结构化输出，我们希望提取所有可用的容器元数据，而不受 UI 显示开关的限制
    let mut collect_config = config.clone();
    collect_config.show_container_id = true;
    collect_config.show_pod_name = true;
    collect_config.show_namespace = true;

    // 采集进程数据
    let processes = collector
        .collect_processes(&collect_config)
        .map_err(|e| format!("Failed to collect processes: {}", e))?;
    
    // 计算采集耗时（保留以便将来分析或调试，目前不输出到 JSON）
    let _duration_ms = start_time.elapsed().as_millis() as u64;
    
    // 转换为AI-Ready格式
    // 丢弃旧的 convert_to_ai_ready，直接在这里格式化为 json 数组
    
    let formatter = top::formatter::TopFormatter::new(config.width.unwrap_or(120), config.summary_mem_scale, config.task_mem_scale, false);
    let header_line = formatter.format_header(config.show_container_id, config.show_pod_name, config.show_namespace);
    let headers: Vec<String> = header_line.split_whitespace().map(|s| s.to_string()).collect();
    
    // 根据用户要求，直接输出纯值的进程数据数组，丢弃外层对象和键名
    // 并在输出的第一行加上表头数组 (动态计算与文本输出一致的表头)
    let result = if cli.json {
        let mut output_rows = Vec::with_capacity(processes.len());
        
        for p in &processes {
            let mut row = Vec::new();
            
            // 为了完全对齐 top 的输出列，我们需要按照 formatter 里的顺序取值
            // PID USER PR NI VIRT RES SHR S %CPU %MEM TIME+ COMMAND
            row.push(serde_json::json!(p.pid));
            
            let user = if p.user.len() > 9 { &p.user[..9] } else { &p.user };
            row.push(serde_json::json!(user));
            
            row.push(serde_json::json!(p.priority));
            row.push(serde_json::json!(p.nice));
            
            // 内存由于带了单位，直接提取格式化后的值（TopFormatter 的 format_memory_value 私有，但我们可以用 formatter 提供的完整格式化方法来提取。不过最简单的是直接获取各个值）
            // 但是我们要的不是带单位的字符串，而是原始数值，以保留 JSON 的数值特性
            row.push(serde_json::json!(p.virt * 1024)); // Bytes
            row.push(serde_json::json!(p.res * 1024));
            row.push(serde_json::json!(p.shr * 1024));
            
            row.push(serde_json::json!(p.state.to_string()));
            
            let cpu = (p.cpu_percent * 10.0).trunc() / 10.0;
            row.push(serde_json::json!(cpu));
            
            let mem = (p.mem_percent * 10.0).trunc() / 10.0;
            row.push(serde_json::json!(mem));
            
            // 时间转换
            let total_secs = p.time.as_secs();
            let centisecs = p.time.subsec_millis() / 10;
            let hours = total_secs / 3600;
            let minutes = (total_secs % 3600) / 60;
            let seconds = total_secs % 60;
            let time_str = if hours >= 24 {
                let days = hours / 24;
                let hours = hours % 24;
                format!("{}+{:02}:{:02}", days, hours, minutes)
            } else if hours > 0 {
                format!("{:>3}:{:02}:{:02}", hours, minutes, seconds)
            } else {
                format!("{:>3}:{:02}.{:02}", minutes, seconds, centisecs)
            };
            row.push(serde_json::json!(time_str.trim()));
            
            if config.show_container_id {
                row.push(serde_json::json!(p.container_id));
            }
            if config.show_pod_name {
                row.push(serde_json::json!(p.pod_name));
            }
            if config.show_namespace {
                row.push(serde_json::json!(p.namespace));
            }
            
            let command = formatter.format_command(p, config.show_cmdline, config.show_container_id, config.show_pod_name, config.show_namespace);
            row.push(serde_json::json!(command));
            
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

        if cli.pretty {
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
            Ok(())
        }
        Err(e) => Err(e),
    }
}
