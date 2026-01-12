//! ps 命令入口点
//!
//! 本模块实现 ps 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（--help、-V）
//! - 启动运行器

use std::process::ExitCode;

use ps::{cli, Config, Runner};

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
            eprintln!("ps: {}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 6. 创建并运行 Runner
    let runner = Runner::new(config);
    if let Err(e) = runner.run() {
        eprintln!("ps: {}", e);
        return ExitCode::from(e.exit_code() as u8);
    }

    ExitCode::SUCCESS
}
