//! top 命令入口点
//!
//! 本模块实现 top 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-O、-h、-V）
//! - 启动运行器

use std::process::ExitCode;

use top::{cli, Config, Runner};

fn main() -> ExitCode {
    let cli_result = cli::parse();

    // 处理 -h/--help 选项：显示帮助信息并退出
    // 需求 9.1: 当用户使用 -h 或 --help 运行 top 时，top 应向 stdout 显示帮助信息并以退出码 0 退出
    if cli_result.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 处理 -O 选项：列出所有字段名并退出
    // 需求 12.2: 当用户指定 -O 时，top 应输出所有可用字段名并退出
    if cli_result.list_fields {
        cli::print_field_names();
        return ExitCode::SUCCESS;
    }

    // 构建配置
    let config = match Config::from_cli(&cli_result) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("top: {}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 创建并运行 Runner
    let mut runner = Runner::new(config);
    let exit_code = runner.run();

    ExitCode::from(exit_code as u8)
}
