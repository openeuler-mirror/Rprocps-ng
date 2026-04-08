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

use kill::{cli, Config, Runner};

/// 程序入口点
///
/// 遵循统一入口模式：解析参数 → 处理帮助/版本 → 构建配置 → 运行器执行
///
/// # 退出码
///
/// - `0`: 成功
/// - `1`: 失败（解析错误、信号发送失败等）
fn main() -> ExitCode {
    // 1. 解析命令行参数，处理 clap 错误
    let cli_args = match cli::try_parse() {
        Ok(args) => args,
        Err(e) => {
            // 将 clap 错误转换为与 util-linux kill 一致的格式
            let err_str = e.to_string();
            match e.kind() {
                clap::error::ErrorKind::DisplayVersion => {
                    // 版本信息由定制函数处理
                    cli::print_version();
                    return ExitCode::SUCCESS;
                }
                clap::error::ErrorKind::MissingRequiredArgument => {
                    // 缺少必需参数
                    // 检查是否是 -q 选项
                    let args: Vec<String> = std::env::args().collect();
                    if args.iter().any(|arg| arg == "-q" || arg == "--queue") {
                        eprintln!("kill: option '-q' requires an argument");
                    } else if args.iter().any(|arg| arg == "--timeout") {
                        eprintln!("kill: option '--timeout' requires an argument");
                    } else {
                        eprintln!("kill: not enough arguments");
                    }
                    return ExitCode::from(1);
                }
                clap::error::ErrorKind::InvalidValue
                | clap::error::ErrorKind::ValueValidation
                | clap::error::ErrorKind::WrongNumberOfValues => {
                    // 无效值或参数数量错误
                    // 检查是否是 -q 选项
                    let args: Vec<String> = std::env::args().collect();
                    if args.iter().any(|arg| arg == "-q" || arg == "--queue") {
                        eprintln!("kill: option '-q' requires an argument");
                    } else if args.iter().any(|arg| arg == "--timeout") {
                        eprintln!("kill: option '--timeout' requires an argument");
                    } else {
                        eprintln!("kill: not enough arguments");
                    }
                    return ExitCode::from(1);
                }
                _ => {
                    // 其他错误，检查是否是缺少选项参数
                    if err_str.contains("requires an argument")
                        || err_str.contains("a value is required")
                    {
                        // 提取选项名称，与 util-linux kill 错误消息格式一致
                        // clap 的错误消息格式: "a value is required for '--queue <value>' but none was supplied"
                        if err_str.contains("'--queue") {
                            eprintln!("kill: option '-q' requires an argument");
                        } else if err_str.contains("'--timeout") {
                            eprintln!("kill: option '--timeout' requires an argument");
                        } else {
                            // -s 和其他选项使用 "not enough arguments"
                            eprintln!("kill: not enough arguments");
                        }
                        return ExitCode::from(1);
                    }
                    // 其他未知错误
                    let _ = e.print();
                    return ExitCode::from(1);
                }
            }
        }
    };

    // 2. 处理 -h/--help 选项
    if cli_args.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 3. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("kill: {}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 4. 创建并运行 Runner
    let runner = Runner::new(config);
    let exit_code = runner.run();

    ExitCode::from(exit_code as u8)
}
