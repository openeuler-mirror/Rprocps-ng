//! snice - 按条件调整进程优先级
//!
//! 使用 Rust 类型系统保证进程匹配的安全性，完全对齐 procps-ng 的 snice 行为。
//!
//! # 功能
//!
//! - 按用户选择进程并调整优先级
//! - 按终端选择进程并调整优先级
//! - 按命令选择进程并调整优先级
//! - 按 PID 选择进程并调整优先级
//!
//! # 使用示例
//!
//! ```bash
//! # 将用户 user1 的所有进程优先级降低 4（默认值）
//! snice -u user1
//!
//! # 将终端 pts/0 的所有进程优先级降低 10
//! snice -n 10 -t pts/0
//!
//! # 将命令 bash 的所有进程优先级提高 5（需要权限）
//! snice -n -5 -c bash
//! ```

use snice::cli;
use snice::runner::Runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功调整优先级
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
