//! w - 显示当前登录用户及其活动
//!
//! 使用 Rust 实现的 procps-ng w 命令，显示当前登录用户及其正在执行的操作。
//!
//! # 功能
//!
//! - 显示当前登录用户列表
//! - 显示系统运行时间和负载
//! - 显示用户空闲时间、CPU 使用情况
//! - 支持短格式输出
//! - 支持用户过滤
//!
//! # 使用示例
//!
//! ```bash
//! # 显示所有登录用户
//! w
//!
//! # 省略标题行
//! w -h
//!
//! # 短格式输出
//! w -s
//!
//! # 显示特定用户
//! w root
//! ```

use w::cli;
use w::runner::Runner;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功
/// - `1`: 失败（I/O 错误、解析错误等）
fn main() {
    // 解析命令行参数并获取配置
    let config = match cli::parse() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("w: {e}");
            std::process::exit(e.exit_code());
        }
    };

    // 创建运行器并执行
    let runner = Runner::new(config);
    let exit_code = runner.run();

    // 退出程序
    std::process::exit(exit_code);
}
