//! skill - 按条件向进程发送信号
//!
//! 使用 Rust 类型系统保证进程匹配的安全性，完全对齐 procps-ng 的 skill 行为。
//!
//! # 功能
//!
//! - 按用户选择进程并发送信号
//! - 按终端选择进程并发送信号
//! - 按命令选择进程并发送信号
//! - 支持多种信号指定方式
//!
//! # 使用示例
//!
//! ```bash
//! # 向用户 user1 的所有进程发送 SIGTERM
//! skill -u user1
//!
//! # 向终端 pts/0 的所有进程发送 SIGKILL
//! skill -9 -t pts/0
//!
//! # 向命令 bash 的所有进程发送 SIGHUP
//! skill -HUP -c bash
//! ```

use skill::cli;
use skill::runner::Runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功发送信号
/// - `1`: 发生错误（无效参数、权限拒绝等）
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
    let runner = Runner::new(config);

    // 执行主逻辑
    let exit_code = runner.run();

    // 退出程序
    std::process::exit(exit_code);
}
