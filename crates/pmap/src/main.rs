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

use pmap::{print_help, print_help_to_stderr, print_version, Config, PmapRunner};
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
    // 1. 尝试解析命令行参数
    let cli = match pmap::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // 将 clap 错误转换为与原生 pmap 兼容的格式
            // 注意：不要使用 e.print() 或 e.exit()，因为它们会输出clap的错误消息
            handle_parse_error(e);
            return ExitCode::FAILURE;
        }
    };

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
            let error_msg = e.to_string();
            // 检查是否是互斥选项错误
            if error_msg.contains("mutually exclusive") {
                // 提取原始错误消息（去掉 "无效参数: " 前缀）
                let msg = if let Some(pos) = error_msg.find("options") {
                    &error_msg[pos..]
                } else {
                    &error_msg
                };
                eprintln!("pmap: {}", msg);
                return ExitCode::FAILURE;
            }
            // 对于空PID列表的错误，不输出错误消息，直接显示帮助
            // 原生pmap在没有PID时不显示错误消息
            // 不输出任何错误消息，直接显示帮助
            eprintln!();
            print_help_to_stderr();
            return ExitCode::FAILURE;
        }
    };

    // 5. 创建运行器并执行
    let runner = PmapRunner::new(config);

    match runner.run() {
        Ok(exit_code) => {
            if exit_code == 0 {
                ExitCode::SUCCESS
            } else if exit_code == 42 {
                ExitCode::from(42)
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            // 对于验证错误（如空PID列表），不输出错误消息，直接显示帮助
            // 原生pmap在没有PID时不显示错误消息
            if e.contains("进程") && e.contains("ID") {
                // 不输出错误消息，不输出空行，print_help_to_stderr()会处理
            } else {
                eprintln!("pmap: {}", e);
                eprintln!();
            }
            print_help_to_stderr();
            ExitCode::FAILURE
        }
    }
}

/// 处理命令行解析错误，转换为与原生 pmap 兼容的格式
fn handle_parse_error(e: clap::Error) {
    use clap::error::ErrorKind;
    
    // 获取错误消息，但不使用 e.print() 或 println!("{}", e)
    // 因为那会输出clap格式化的错误
    let error_msg = format!("{}", e);
    
    match e.kind() {
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            // clap 对于缺少选项值和无效值都返回 InvalidValue
            // 需要根据错误消息来区分
            if error_msg.contains("a value is required") {
                // 缺少必需参数值的情况（如 -A, -C, -N）
                if error_msg.contains("'--range") {
                    eprintln!("/usr/bin/pmap: option requires an argument -- 'A'");
                } else if error_msg.contains("'--read-rc-from") {
                    eprintln!("/usr/bin/pmap: option requires an argument -- 'C'");
                } else if error_msg.contains("'--create-rc-to") {
                    eprintln!("/usr/bin/pmap: option requires an argument -- 'N'");
                } else {
                    // 其他缺少参数的情况，输出一个空行
                    // 注意：不要在这里输出空行，print_help_to_stderr()会处理
                }
                // 不要在这里输出额外的空行，print_help_to_stderr()的第一行就是空行
                print_help_to_stderr();
            } else {
                // 无效的值（如非数字 PID）
                // 原生 pmap 不显示错误消息，直接显示帮助
                // 使用带前导空行的print_help_to_stderr
                print_help_to_stderr();
            }
        }
        ErrorKind::UnknownArgument => {
            // 未知参数（如 -1 被当作选项）
            if error_msg.contains("'-1'") {
                eprintln!("/usr/bin/pmap: invalid option -- '1'");
            } else {
                // 其他未知参数，不输出错误消息
            }
            // 不要在这里输出额外的空行
            print_help_to_stderr();
        }
        _ => {
            // 其他错误，不输出错误消息，直接显示帮助
            print_help_to_stderr();
        }
    }
}
