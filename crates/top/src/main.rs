//! top 命令入口点
//!
//! 本模块实现 top 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-O、-h、-V、--schema-version）
//! - 启动运行器
//! - 支持结构化输出（JSON/YAML）

use std::process::ExitCode;

use libproc;
use top::{cli, Config, Runner};

fn main() -> ExitCode {
    let cli_result = cli::parse();

    // 初始化容器感知功能
    // 在工具启动时读取环境变量并设置全局标志
    libproc::init_container_awareness();
    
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
            eprintln!("top: {}", e);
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
    use libproc::schema::{collect_system_metadata, DataSchema, Output, SchemaMetadata};
    use libproc::{ProcessInfo, ProcessList};
    use top::collector::SystemCollector;
    
    // 记录开始时间
    let start_time = std::time::Instant::now();
    
    // 创建采集器
    let mut collector = SystemCollector::new();
    
    // 采集进程数据
    let processes = collector
        .collect_processes(config)
        .map_err(|e| format!("Failed to collect processes: {}", e))?;
    
    // 计算采集耗时
    let duration_ms = start_time.elapsed().as_millis() as u64;
    
    // 转换为AI-Ready格式
    let ai_processes: Vec<ProcessInfo> = processes
        .iter()
        .filter_map(|p| match convert_to_ai_ready(p) {
            Ok(info) => Some(info),
            Err(e) => {
                eprintln!("Warning: Failed to convert process {}: {}", p.pid, e);
                None
            }
        })
        .collect();
    
    // 构建系统元数据
    let mut metadata = collect_system_metadata();
    metadata.collection_metadata.collection_duration_ms = duration_ms;
    
    // 构建进程列表包装器
    let process_list = ProcessList {
        processes: ai_processes,
    };
    
    // 构建顶层输出结构
    let output = Output {
        schema: SchemaMetadata {
            name: ProcessList::schema_name().to_string(),
            version: ProcessList::schema_version().to_string(),
        },
        timestamp: chrono::Utc::now().to_rfc3339(),
        metadata,
        data: process_list,
    };
    
    // 序列化输出
    let result = if cli.json {
        if cli.pretty {
            serde_json::to_string_pretty(&output)
        } else {
            serde_json::to_string(&output)
        }
        .map_err(|e| format!("JSON serialization failed: {}", e))
    } else {
        serde_yaml::to_string(&output)
            .map_err(|e| format!("YAML serialization failed: {}", e))
    };
    
    match result {
        Ok(s) => {
            println!("{}", s);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// 转换top::types::ProcessInfo到libproc::ProcessInfo
fn convert_to_ai_ready(p: &top::types::ProcessInfo) -> Result<libproc::ProcessInfo, String> {
    use libproc::ProcessInfo;
    
    // 将进程状态字符转换为标准化字符串
    let state = state_to_string(p.state);
    
    // 构建命令行字符串
    let cmdline = if !p.cmdline.is_empty() {
        p.cmdline.join(" ")
    } else {
        format!("[{}]", p.command)
    };
    
    // top的内存单位是KiB,需要转换为字节
    Ok(ProcessInfo {
        pid: p.pid,
        ppid: 0, // top的ProcessInfo没有ppid,使用0作为占位符
        comm: p.command.clone(),
        cmdline,
        state: state.to_string(),
        vsize_bytes: p.virt * 1024, // KiB -> bytes
        rss_bytes: p.res * 1024,    // KiB -> bytes
        cpu_ticks: (p.time.as_secs_f64() * 100.0) as u64, // 假设100 Hz
        utime_ticks: 0, // top不单独提供utime
        stime_ticks: 0, // top不单独提供stime
        start_time: 0,  // top不提供start_time
        uid: 0,         // top不提供uid
        gid: 0,         // top不提供gid
        container_id: None,
        pod_name: None,
        namespace: None,
        container_runtime: None,
    })
}

/// 将进程状态字符转换为标准化字符串
fn state_to_string(state: char) -> &'static str {
    match state {
        'R' => "running",
        'S' => "sleeping",
        'D' => "disk sleep",
        'Z' => "zombie",
        'T' => "stopped",
        't' => "tracing stop",
        'W' => "paging",
        'X' => "dead",
        'x' => "dead",
        'K' => "wakekill",
        'P' => "parked",
        'I' => "idle",
        _ => "unknown",
    }
}
