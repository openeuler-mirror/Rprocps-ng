//! ps 命令入口点
//!
//! 本模块实现 ps 命令的入口逻辑，负责：
//! - 解析命令行参数（支持 BSD/UNIX/GNU 三种风格）
//! - 处理特殊选项（--help、-V/--version、L）
//! - 构建运行时配置
//! - 启动运行器执行主逻辑
//! - 处理错误并返回正确的退出码
//!
//! # 退出码
//!
//! 与上游 procps-ng ps 保持一致：
//! - 0: 成功
//! - 1: 一般错误（如无效 PID、无效用户等）
//! - 2: 参数错误（如无效选项、选项冲突等）
//!
//! # 示例
//!
//! ```bash
//! # 显示所有进程
//! ps -e
//! ps aux
//!
//! # 显示指定 PID 的进程
//! ps -p 1,2,3
//!
//! # 自定义输出格式
//! ps -o pid,comm,args
//!
//! # 显示帮助
//! ps --help
//! ps --help simple
//! ```

use std::process::ExitCode;

use ps::{cli, Config, Runner};

/// ps 命令入口函数
///
/// 执行流程：
/// 1. 解析命令行参数
/// 2. 处理 --help 选项（显示帮助信息并退出）
/// 3. 处理 -V/--version 选项（显示版本信息并退出）
/// 4. 处理 L 选项（显示格式说明符列表并退出）
/// 5. 构建运行时配置
/// 6. 创建并运行 Runner
/// 7. 处理错误并返回退出码
fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli_args = cli::parse();

    // 2. 处理 --help 选项
    if let Some(section) = &cli_args.help {
        if section.is_empty() {
            cli::print_help(None);
        } else {
            cli::print_help(Some(section));
        }
        return ExitCode::SUCCESS;
    }

    // 3. 处理 -V/--version 选项
    if cli_args.version {
        cli::print_version();
        return ExitCode::SUCCESS;
    }

    // 4. 处理 L 选项（显示格式说明符）
    if cli_args.show_format_specifiers {
        cli::print_format_specifiers();
        return ExitCode::SUCCESS;
    }

    // 5. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{}", e);
            cli::print_error_usage();
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 6. 创建并运行 Runner
    let runner = Runner::new(config);
    match runner.run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1), // 没有匹配的进程
        Err(e) => {
            eprintln!("{}", e);
            cli::print_error_usage();
            ExitCode::from(e.exit_code() as u8)
        }
    }
}
