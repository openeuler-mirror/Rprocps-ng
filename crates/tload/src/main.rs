//! tload 命令主程序
//!
//! 图形化显示系统负载平均值

use std::process::ExitCode;
use tload::cli::Cli;
use tload::config::Config;
use tload::runner::Runner;

/// 主程序入口
///
/// # 功能
///
/// 1. 解析命令行参数
/// 2. 处理特殊选项（--help, --version）
/// 3. 构建配置
/// 4. 创建并运行 Runner
/// 5. 处理错误并返回退出码
///
/// # 退出码
///
/// - 0: 正常退出
/// - 1: 发生错误
fn main() -> ExitCode {
    // 解析命令行参数
    let cli = Cli::parse_args();

    // 处理版本选项
    cli.handle_version();

    // 处理帮助选项
    cli.handle_help();

    // 创建配置
    let config = match Config::from_cli(cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("tload: {}", e);
            eprintln!("Try 'tload --help' for more information.");
            return ExitCode::FAILURE;
        }
    };

    // 创建并运行 Runner
    let mut runner = match Runner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            eprintln!("tload: {}", e);
            return ExitCode::FAILURE;
        }
    };

    // 执行主逻辑
    if let Err(e) = runner.run() {
        eprintln!("tload: {}", e);
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
