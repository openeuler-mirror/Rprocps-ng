//! pkill - 根据名称和其他属性向进程发送信号
//!
//! 使用 Rust 类型系统保证进程匹配的安全性，完全对齐 procps-ng 的 pkill 行为。
//!
//! # 功能
//!
//! - 根据进程名或命令行匹配进程并发送信号
//! - 支持正则表达式和精确匹配
//! - 支持多种过滤条件（用户、终端、父进程等）
//! - 支持多种信号指定方式
//!
//! # 使用示例
//!
//! ```bash
//! # 终止名为 firefox 的进程
//! pkill firefox
//!
//! # 发送 SIGKILL 信号
//! pkill -9 firefox
//! pkill -KILL firefox
//! pkill --signal KILL firefox
//!
//! # 匹配完整命令行
//! pkill -f "python script.py"
//!
//! # 按用户过滤
//! pkill -u root sshd
//!
//! # 显示被信号影响的进程
//! pkill -e firefox
//! ```

use pkill::cli;
use pkill::runner::Runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功发送信号
/// - `1`: 未找到匹配进程
/// - `2`: 语法错误或无效参数
/// - `3`: 致命错误
fn main() {
    // 解析命令行参数
    let config = match cli::parse() {
        Ok(config) => config,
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
