//! tload 命令主程序
//!
//! 图形化显示系统负载平均值

use std::process::ExitCode;
use tload::cli::Cli;
use tload::config::Config;
use tload::runner::Runner;
use clap::Parser;

/// 从 clap 错误信息中提取无效的参数值
///
/// # 参数
///
/// * `error_msg` - clap 生成的错误信息
///
/// # 返回值
///
/// 如果能提取到无效值，返回 Some(value)，否则返回 None
fn extract_invalid_value(error_msg: &str) -> Option<String> {
    // clap 的错误信息格式通常是: "error: invalid value 'xxx' for ..."
    // 或者: "error: ... 'xxx' ..."
    if let Some(start) = error_msg.find("'") {
        if let Some(end) = error_msg[start + 1..].find("'") {
            return Some(error_msg[start + 1..start + 1 + end].to_string());
        }
    }
    None
}

/// 检查错误是否是缺少参数值的错误
///
/// # 参数
///
/// * `error_msg` - clap 生成的错误信息
///
/// # 返回值
///
/// 如果是缺少参数值的错误，返回 Some(选项名称)，否则返回 None
fn extract_missing_value_option(error_msg: &str) -> Option<char> {
    // clap 的错误信息格式: "error: a value is required for '--delay <secs>' but none was supplied"
    if error_msg.contains("a value is required") && error_msg.contains("but none was supplied") {
        // 尝试提取短选项名称
        if error_msg.contains("'--delay") {
            return Some('d');
        } else if error_msg.contains("'--scale") {
            return Some('s');
        }
    }
    None
}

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
    // 解析命令行参数，捕获 clap 错误并自定义输出
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // 提取导致错误的参数值
            let error_msg = e.to_string();
            
            // 检查是否是缺少参数值的错误
            if let Some(option) = extract_missing_value_option(&error_msg) {
                eprintln!("tload: option requires an argument -- '{}'", option);
                tload::cli::print_help_to_stderr();
                return ExitCode::FAILURE;
            }
            
            // 尝试从错误信息中提取无效的参数值
            if let Some(invalid_value) = extract_invalid_value(&error_msg) {
                eprintln!("tload: failed to parse argument: '{}'", invalid_value);
            } else {
                // 如果无法提取，使用通用错误信息
                eprintln!("tload: failed to parse argument");
            }
            return ExitCode::FAILURE;
        }
    };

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
