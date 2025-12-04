//! tload 命令主程序
//!
//! 图形化显示系统负载平均值

use std::process::ExitCode;
use tload::cli::ArgParser;
use tload::runner::TloadRunner;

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
#[tokio::main]
async fn main() -> ExitCode {
    // 1. 解析命令行参数
    let args: Vec<String> = std::env::args().collect();
    let mut parser = ArgParser::new(args);

    // 2. 解析参数并处理特殊选项
    let config = match parser.parse() {
        Ok(config) => config,
        Err(e) => {
            // 检查是否是帮助或版本请求
            if e == "help" {
                // 打印帮助信息
                tload::cli::print_help();
                return ExitCode::SUCCESS;
            } else if e == "version" {
                // 打印版本信息
                tload::cli::print_version();
                return ExitCode::SUCCESS;
            } else {
                // 其他错误
                eprintln!("tload: {}", e);
                eprintln!("Try 'tload --help' for more information.");
                return ExitCode::FAILURE;
            }
        }
    };

    // 3. 创建 TloadRunner
    let mut runner = match TloadRunner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            eprintln!("tload: failed to initialize: {}", e);
            return ExitCode::FAILURE;
        }
    };

    // 4. 运行 tload
    match runner.run().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tload: {}", e);
            ExitCode::FAILURE
        }
    }
}
