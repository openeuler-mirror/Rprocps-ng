//! slabtop 命令入口点
//!
//! 本模块实现 slabtop 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-h、-V）
//! - 启动运行器

use std::process::ExitCode;

use slabtop::{cli, Config, Runner};

fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli_args = cli::parse();

    // 2. 处理 -h/--help 选项
    if cli_args.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 3. 处理 -V/--version 选项
    if cli_args.version {
        cli::print_version();
        return ExitCode::SUCCESS;
    }

    // 4. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("slabtop: {}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 5. 创建并运行 Runner
    let mut runner = Runner::new(config);
    let exit_code = runner.run();

    ExitCode::from(exit_code as u8)
}
