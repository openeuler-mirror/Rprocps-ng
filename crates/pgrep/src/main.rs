//! pgrep - 根据名称和其他属性查找进程
//!
//! 使用 Rust 类型系统保证进程匹配的安全性，完全对齐 procps-ng 的 pgrep 行为。
//!
//! # 功能
//!
//! - 根据进程名或命令行匹配进程
//! - 支持正则表达式和精确匹配
//! - 支持多种过滤条件（用户、终端、父进程等）
//! - 支持多种输出格式
//!
//! # 使用示例
//!
//! ```bash
//! # 查找名为 bash 的进程
//! pgrep bash
//!
//! # 显示进程名
//! pgrep -l bash
//!
//! # 匹配完整命令行
//! pgrep -f "python script.py"
//!
//! # 按用户过滤
//! pgrep -u root sshd
//! ```

use pgrep::cli::{self, ParseResult};
use pgrep::runner::Runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 找到匹配进程
/// - `1`: 未找到匹配进程
/// - `2`: 语法错误或其他错误
fn main() {
    // 解析命令行参数
    let config = match cli::parse() {
        Ok(ParseResult::Help) => {
            cli::print_help();
            std::process::exit(0);
        }
        Ok(ParseResult::Config(config)) => *config,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(e.exit_code());
        }
    };

    // 创建运行器并执行
    let runner = match Runner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(e.exit_code());
        }
    };

    // 执行主逻辑
    let exit_code = runner.run();

    // 退出程序
    std::process::exit(exit_code);
}
