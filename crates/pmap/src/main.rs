//! pmap - 报告进程的内存映射
//!
//! 这是 procps-ng 中 pmap 命令的 Rust 实现。
//!
//! # 用法
//!
//! ```text
//! pmap [options] PID [PID ...]
//! ```
//!
//! # 选项
//!
//! - `-x, --extended`: 显示详细信息
//! - `-X`: 显示更详细的信息（根据 /proc/PID/smaps）
//! - `-XX`: 显示内核提供的所有信息
//! - `-d, --device`: 显示设备格式
//! - `-q, --quiet`: 不显示头部和尾部
//! - `-p, --show-path`: 在映射列中显示路径
//! - `-A, --range=<low>[,<high>]`: 将结果限制在给定范围内
//! - `-c, --read-rc`: 读取默认 rc 文件
//! - `-C, --read-rc-from=<file>`: 从文件读取 rc
//! - `-n, --create-rc`: 创建新的默认 rc
//! - `-N, --create-rc-to=<file>`: 创建新的 rc 到文件
//! - `-h, --help`: 显示帮助信息并退出
//! - `-V, --version`: 显示版本信息并退出

use pmap::{parse, print_help, print_version, Config, PmapRunner};
use std::process::ExitCode;

/// 主程序入口
///
/// # 执行流程
///
/// 1. 解析命令行参数
/// 2. 处理特殊选项（-h, -V）
/// 3. 从 CLI 构建 Config
/// 4. 创建并运行 PmapRunner
/// 5. 返回退出码
fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli = parse();

    // 2. 处理 -h/--help 选项
    if cli.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    // 3. 处理 -V/--version 选项
    if cli.version {
        print_version();
        return ExitCode::SUCCESS;
    }

    // 4. 从 CLI 构建 Config
    let config = match Config::from_cli(&cli) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("pmap: {}", e);
            eprintln!("Try 'pmap --help' for more information.");
            return ExitCode::FAILURE;
        }
    };

    // 5. 创建运行器并执行
    let runner = PmapRunner::new(config);

    match runner.run() {
        Ok(exit_code) => {
            if exit_code == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(exit_code as u8)
            }
        }
        Err(e) => {
            eprintln!("pmap: {}", e);
            ExitCode::FAILURE
        }
    }
}
