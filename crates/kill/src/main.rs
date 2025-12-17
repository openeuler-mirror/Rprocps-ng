//! kill - 向进程发送信号
//!
//! 使用 Rust 类型系统保证信号处理的安全性，完全对齐 util-linux 的 kill 行为。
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

use std::process::ExitCode;

use kill::cli;

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 退出码
///
/// - `0`: 成功
/// - `1`: 失败（解析错误、信号发送失败等）
fn main() -> ExitCode {
    // 1. 解析命令行参数
    // 注意：-V/--version 由 clap 自动处理
    let cli_args = cli::parse();

    // 2. 处理 -h/--help 选项
    if cli_args.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 3. 构建配置并运行
    // TODO: 在后续任务中实现 Config::from_cli() 和 Runner
    // 目前先输出一个占位消息
    eprintln!("kill: 功能实现中...");
    eprintln!("  list: {}", cli_args.list);
    eprintln!("  table: {}", cli_args.table);
    eprintln!("  signal: {:?}", cli_args.signal);
    eprintln!("  args: {:?}", cli_args.args);

    ExitCode::SUCCESS
}
