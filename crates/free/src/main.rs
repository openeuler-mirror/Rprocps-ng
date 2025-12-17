//! free 命令入口点
//!
//! 解析命令行参数，处理帮助和版本选项，创建 Runner 并执行。
//! 自定义错误处理以匹配上游 procps-ng free 的错误格式和退出码。

use clap::error::ErrorKind;
use clap::Parser;
use free::cli::{self, Cli};
use free::config::Config;
use free::runner::Runner;

fn main() {
    // 使用 try_parse 捕获解析错误，以便自定义错误格式
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            handle_clap_error(e);
            std::process::exit(1);
        }
    };

    // 处理 --help 选项
    if cli.help {
        cli::print_upstream_help();
        return;
    }

    // 处理 --version 选项
    if cli.version {
        cli::print_upstream_version();
        return;
    }

    // 从命令行参数构建配置
    let config = match Config::from_cli(&cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("free: {e}");
            std::process::exit(e.exit_code());
        }
    };

    // 创建 Runner 并执行
    let mut runner = Runner::new(config);
    let exit_code = runner.run();
    std::process::exit(exit_code);
}

/// 处理 clap 解析错误，输出与上游 procps-ng free 兼容的错误格式
fn handle_clap_error(e: clap::Error) {
    // 获取程序路径（argv[0]），用于无效选项错误消息前缀
    // 上游 procps-ng 对无效选项使用 program_invocation_name（完整 argv[0]）
    let program_path = std::env::args()
        .next()
        .unwrap_or_else(|| "free".to_string());

    // 获取程序名（不含路径），用于互斥选项错误消息前缀
    // 上游 procps-ng 对互斥选项使用 program_invocation_short_name（只有程序名）
    let program_name = std::path::Path::new(&program_path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "free".to_string());

    match e.kind() {
        // 互斥选项冲突（如 -b -k）
        // 上游使用 program_invocation_short_name
        ErrorKind::ArgumentConflict => {
            eprintln!("{}: Multiple unit options don't make sense.", program_name);
        }
        // 无效选项
        // 上游使用 program_invocation_name（由 getopt 输出）
        ErrorKind::UnknownArgument => {
            let error_str = e.to_string();
            if let Some(opt) = extract_invalid_option(&error_str) {
                print_invalid_option_error(&program_path, &opt);
            } else {
                eprintln!("{}: unrecognized option", program_path);
            }
            print_usage_and_help_to_stderr();
        }
        // 其他错误类型
        _ => {
            let error_str = e.to_string();
            if error_str.contains("unexpected argument") {
                if let Some(opt) = extract_unexpected_argument(&error_str) {
                    print_invalid_option_error(&program_path, &opt);
                    print_usage_and_help_to_stderr();
                } else {
                    eprintln!("{}: {}", program_path, simplify_error_message(&error_str));
                    print_usage_and_help_to_stderr();
                }
            } else if error_str.contains("cannot be used with") {
                // 互斥选项 - 使用程序名
                eprintln!("{}: Multiple unit options don't make sense.", program_name);
            } else {
                eprintln!("{}: {}", program_path, simplify_error_message(&error_str));
                print_usage_and_help_to_stderr();
            }
        }
    }
}

/// 打印无效选项错误消息
fn print_invalid_option_error(program_path: &str, opt: &str) {
    if opt.starts_with("--") {
        eprintln!("{}: unrecognized option '{}'", program_path, opt);
    } else if opt.starts_with('-') && opt.len() == 2 {
        // 短选项格式：-x
        let ch = opt.chars().nth(1).unwrap_or('?');
        eprintln!("{}: invalid option -- '{}'", program_path, ch);
    } else {
        eprintln!("{}: unrecognized option '{}'", program_path, opt);
    }
}

/// 从 clap 错误信息中提取无效选项名
fn extract_invalid_option(error_str: &str) -> Option<String> {
    // clap 格式: "error: unexpected argument '--invalid' found"
    if let Some(start) = error_str.find('\'') {
        if let Some(end) = error_str[start + 1..].find('\'') {
            return Some(error_str[start + 1..start + 1 + end].to_string());
        }
    }
    None
}

/// 从 "unexpected argument" 错误中提取参数
fn extract_unexpected_argument(error_str: &str) -> Option<String> {
    // clap 格式: "error: unexpected argument '--invalid' found"
    if let Some(start) = error_str.find("unexpected argument '") {
        let rest = &error_str[start + 21..];
        if let Some(end) = rest.find('\'') {
            return Some(rest[..end].to_string());
        }
    }
    // 备用格式
    extract_invalid_option(error_str)
}

/// 简化 clap 错误消息
fn simplify_error_message(error_str: &str) -> String {
    // 移除 "error: " 前缀
    let msg = error_str.strip_prefix("error: ").unwrap_or(error_str);
    // 只取第一行
    msg.lines().next().unwrap_or(msg).to_string()
}

/// 打印用法和帮助信息到 stderr（与上游格式一致）
fn print_usage_and_help_to_stderr() {
    cli::print_upstream_help_to_stderr();
}
