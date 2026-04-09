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
            if e == "DisplayVersion" {
                cli::print_version();
                return ExitCode::SUCCESS;
            }
            if e.starts_with("unrecognized option") {
                // kill: unrecognized option '--invalid-option'
                eprintln!("kill: {}", e);
            } else if e.starts_with("option requires an argument") {
                if e.contains("'q'") || e.contains("'queue'") {
                    eprintln!("kill: option '-q' requires an argument");
                } else if e.contains("'timeout'") {
                    eprintln!("kill: option '--timeout' requires an argument");
                } else {
                    eprintln!("kill: not enough arguments");
                }
            } else {
                eprintln!("kill: {}", e);
            }
            return ExitCode::from(1);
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
