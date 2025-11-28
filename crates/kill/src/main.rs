//! kill - 向进程发送信号
//!
//! 使用 Rust 类型系统保证信号处理的安全性，完全对齐 procps-ng 的 kill 行为。
//!
//! # 功能
//!
//! - 向进程发送信号（支持 PID、进程组）
//! - 列出所有可用信号（表格格式、单行格式）
//! - 查询特定信号的信息
//! - 支持标准信号和实时信号
//!
//! # 使用示例
//!
//! ```bash
//! # 发送 SIGTERM 到进程 1234
//! kill 1234
//!
//! # 发送 SIGKILL 到进程 1234
//! kill -9 1234
//!
//! # 列出所有信号
//! kill -l
//!
//! # 查询信号
//! kill -l SIGTERM
//! ```

use kill::cli;
use kill::runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功
/// - `1`: 失败（解析错误、信号发送失败等）
fn main() {
    // 解析命令行参数
    let config = match cli::parse() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("kill: {e}");
            std::process::exit(1);
        }
    };

    // 执行主逻辑
    let exit_code = runner::run(&config);

    // 退出程序
    std::process::exit(exit_code);
}
