//! tload 命令主程序
//!
//! 图形化显示系统负载平均值

use std::process::ExitCode;
use tload::cli::Cli;
use tload::config::Config;
// use tload::runner::TloadRunner;

/// 主程序入口
///
/// # 功能
///
/// 1. 解析命令行参数
/// 2. 处理特殊选项（--help, --version）
/// 3. 构建配置
/// 4. 创建并运行 TloadRunner
/// 5. 处理错误并返回退出码
///
/// # 退出码
///
/// - 0: 正常退出
/// - 1: 发生错误
fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli = Cli::parse_args();

    // 2. 处理特殊选项
    cli.handle_help();
    cli.handle_version();

    // 3. 构建配置
    let config = match Config::from_cli(cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("tload: {}", e);
            eprintln!("Try 'tload --help' for more information.");
            return ExitCode::FAILURE;
        }
    };

    // TODO: 任务 11 - 实现 Runner 模块
    // TODO: 任务 12 - 更新 main.rs 使用新的 Runner
    println!("tload: Runner 模块尚未实现（任务 11）");
    println!("配置: delay={}, scale={}", config.delay, config.scale);

    ExitCode::SUCCESS
}
