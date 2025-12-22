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
            // 检查是否是 clap 错误（已在 cli.rs 中处理过输出）
            let is_clap_error = matches!(
                e,
                PgrepError::InvalidOption(_)
                    | PgrepError::UnrecognizedOption(_)
                    | PgrepError::OptionRequiresArgument(_)
            );

            if !is_clap_error {
                // 非 clap 错误，需要输出错误消息
                let msg = e.to_string();
                if !msg.is_empty() {
                    eprintln!("{e}");
                }
                // 无效信号错误需要打印完整帮助信息（与 procps-ng 保持一致）
                if matches!(e, PgrepError::InvalidSignal(_)) {
                    cli::print_help_to_stderr();
                }
                // NoMatchingCriteria 错误需要输出帮助提示
                if matches!(e, PgrepError::NoMatchingCriteria) {
                    print_help_hint();
                }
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
            }
            std::process::exit(e.exit_code());
        }
    };

    std::process::exit(runner.run());
}
