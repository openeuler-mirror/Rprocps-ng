//! pgrep - 根据名称和其他属性查找进程
//!
//! procps-ng pgrep 命令的 Rust 实现，完全兼容上游行为。

use pgrep::cli::{self, ParseResult};
use pgrep::error::PgrepError;
use pgrep::runner::Runner;

/// 打印帮助提示信息
fn print_help_hint() {
    eprintln!("Try `pgrep --help' for more information.");
}

/// 程序入口点
fn main() {
    let config = match cli::parse() {
        Ok(ParseResult::Help) => {
            cli::print_help();
            std::process::exit(0);
        }
        Ok(ParseResult::Config(config)) => *config,
        Err(e) => {
            // 某些错误类型不输出错误信息（如 InvalidNamespace）
            let msg = e.to_string();
            if !msg.is_empty() {
                eprintln!("{e}");
            }
            // 无效信号错误需要打印完整帮助信息（与 procps-ng 保持一致）
            if matches!(e, PgrepError::InvalidSignal(_)) {
                cli::print_help_to_stderr();
            } else if !msg.is_empty() {
                print_help_hint();
            }
            std::process::exit(e.exit_code());
        }
    };

    let runner = match Runner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            // 某些错误类型不输出错误信息（如 InvalidNamespace）
            let msg = e.to_string();
            if !msg.is_empty() {
                eprintln!("{e}");
                print_help_hint();
            }
            std::process::exit(e.exit_code());
        }
    };

    std::process::exit(runner.run());
}
