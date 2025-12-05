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
//!
//! # 示例
//!
//! ```bash
//! # 显示进程 1234 的内存映射
//! pmap 1234
//!
//! # 显示扩展格式
//! pmap -x 1234
//!
//! # 显示多个进程
//! pmap 1234 5678
//!
//! # 过滤地址范围
//! pmap -A 0x400000,0x500000 1234
//! ```

use pmap::{print_help, print_version, ArgParser, PmapRunner};
use std::process::ExitCode;

/// 主程序入口
///
/// # 执行流程
///
/// 1. 解析命令行参数
/// 2. 处理特殊选项（--help, --version）
/// 3. 构建配置
/// 4. 创建并运行 PmapRunner
/// 5. 返回退出码
///
/// # 退出码
///
/// - `0`: 成功
/// - `1`: 一般错误（配置错误、运行时错误等）
///
/// # 错误处理
///
/// 所有错误都会打印到标准错误输出（stderr），然后返回非零退出码。
fn main() -> ExitCode {
    // 1. 获取命令行参数
    let args: Vec<String> = std::env::args().collect();

    // 2. 创建参数解析器并解析配置
    let mut parser = ArgParser::new(args);
    
    let config = match parser.parse() {
        Ok(c) => c,
        Err(e) => {
            // 3. 处理特殊错误：help 和 version
            if e == "help" {
                print_help();
                return ExitCode::SUCCESS;
            } else if e == "version" {
                print_version();
                return ExitCode::SUCCESS;
            }
            
            // 4. 处理其他错误
            eprintln!("pmap: {}", e);
            eprintln!("Try 'pmap --help' for more information.");
            return ExitCode::FAILURE;
        }
    };

    // 6. 创建运行器
    let runner = PmapRunner::new(config);

    // 7. 运行 pmap
    match runner.run() {
        Ok(exit_code) => {
            // 成功执行，返回运行器返回的退出码
            if exit_code == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(exit_code as u8)
            }
        }
        Err(e) => {
            // 运行时错误
            eprintln!("pmap: {}", e);
            ExitCode::FAILURE
        }
    }
}
