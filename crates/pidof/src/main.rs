//! pidof - 查找正在运行的程序的进程 ID
//!
//! 使用 libproc V2 API 实现高性能进程查找
//! 完全对齐 procps-ng 4.0.5 的 pidof 行为

use libproc::ProcInfo;
use pidof::{cli, config::Config, finder};

fn main() {
    // 解析命令行参数
    let cli_args = match cli::try_parse() {
        Ok(args) => args,
        Err(e) => {
            // 将 clap 错误转换为 procps-ng 兼容的错误消息
            let msg = e.to_string();
            // 提取无效选项信息
            if msg.contains("unexpected argument") || msg.contains("invalid value") {
                // 输出错误信息
                if let Some(opt) = extract_invalid_option(&msg) {
                    if opt.starts_with("--") {
                        eprintln!("pidof: unrecognized option '{}'", opt);
                    } else {
                        eprintln!("pidof: invalid option -- '{}'", opt.trim_start_matches('-'));
                    }
                } else {
                    eprintln!("pidof: {}", msg);
                }
            } else if msg.contains("a value is required") {
                // 缺少参数值
                if let Some(opt) = extract_option_for_missing_value(&msg) {
                    eprintln!("pidof: option requires an argument -- '{}'", opt);
                } else {
                    eprintln!("pidof: {}", msg);
                }
            } else {
                eprintln!("pidof: {}", msg);
            }
            cli::print_usage_stderr();
            std::process::exit(2);
        }
    };

    // 处理帮助选项
    if cli_args.help {
        cli::print_help();
        std::process::exit(0);
    }

    // 处理版本选项
    if cli_args.version {
        cli::print_version();
        std::process::exit(0);
    }

    // 检查是否提供了程序名
    if cli_args.programs.is_empty() {
        cli::print_usage_stderr();
        std::process::exit(2);
    }

    // 转换为 Config
    let config = match Config::from_cli(&cli_args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("pidof: {}", e);
            std::process::exit(2);
        }
    };

    // 创建 ProcInfo 实例（V2 API 入口）
    let info = ProcInfo::new();

    // 执行查找
    let exit_code = finder::run(&info, &config);

    // 退出
    std::process::exit(exit_code);
}

/// 从 clap 错误消息中提取无效选项名称
fn extract_invalid_option(msg: &str) -> Option<String> {
    // 匹配 "unexpected argument 'xxx'" 或 "unexpected argument '--xxx'"
    if let Some(start) = msg.find("unexpected argument '") {
        let rest = &msg[start + 21..];
        if let Some(end) = rest.find('\'') {
            return Some(rest[..end].to_string());
        }
    }
    None
}

/// 从 clap 错误消息中提取缺少参数值的选项名称
fn extract_option_for_missing_value(msg: &str) -> Option<String> {
    // 匹配 "a value is required for '--xxx <YYY>'" 或 "a value is required for '-x <YYY>'"
    if let Some(start) = msg.find("a value is required for '") {
        let rest = &msg[start + 25..];
        if let Some(end) = rest.find('\'') {
            let opt = &rest[..end];
            // 提取短选项字符
            if opt.starts_with("--omit-pid") || opt.starts_with("-o") {
                return Some("o".to_string());
            } else if opt.starts_with("--separator") || opt.starts_with("-S") {
                return Some("S".to_string());
            }
        }
    }
    None
}
