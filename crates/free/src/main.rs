//! free 命令入口点
//!
//! 解析命令行参数，处理帮助和版本选项，创建 Runner 并执行。
//! 自定义错误处理以匹配上游 procps-ng free 的错误格式和退出码。

use free::cli::{self, Cli};
use free::config::Config;
use free::runner::Runner;

fn main() {
    // 使用 try_parse 捕获解析错误，以便自定义错误格式
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            handle_cli_error(&e);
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

/// 处理参数解析错误，输出与上游 procps-ng free 兼容的错误格式
fn handle_cli_error(error_str: &str) {
    let program_path = std::env::args()
        .next()
        .unwrap_or_else(|| "free".to_string());

    let program_name = std::path::Path::new(&program_path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "free".to_string());

    if error_str == "ArgumentConflict" {
        eprintln!("{}: Multiple unit options don't make sense.", program_name);
    } else {
        if error_str.starts_with("unrecognized option") {
            let opt = error_str.strip_prefix("unrecognized option '").unwrap_or(error_str).strip_suffix('\'').unwrap_or(error_str);
            print_invalid_option_error(&program_path, opt);
        } else if error_str.starts_with("invalid option --") {
            eprintln!("{}: {}", program_path, error_str);
        } else if error_str.starts_with("unexpected argument") {
            let opt = error_str.strip_prefix("unexpected argument '").unwrap_or(error_str).strip_suffix('\'').unwrap_or(error_str);
            print_invalid_option_error(&program_path, opt);
        } else {
            eprintln!("{}: {}", program_path, error_str);
        }
        print_usage_and_help_to_stderr();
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

/// 打印用法和帮助信息到 stderr（与上游格式一致）
fn print_usage_and_help_to_stderr() {
    cli::print_upstream_help_to_stderr();
}
