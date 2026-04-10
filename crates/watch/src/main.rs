//! watch 命令的程序入口
//!
//! 本模块实现 watch 命令的 main 函数，负责：
//! - 解析命令行参数
//! - 创建并运行 WatchRunner
//! - 处理错误和退出码

use watch::cli::{parse_args, print_help, print_version};
use watch::runner::WatchRunner;
use watch::types::WatchError;

/// 处理错误并返回适当的退出码
///
/// 根据错误类型返回不同的退出码，并打印友好的错误消息。
///
/// # 参数
///
/// * `error` - 要处理的错误
///
/// # 返回值
///
/// 返回适当的退出码：
/// - `ConfigError`: 1（配置错误）
/// - `ExecuteError`: 2（命令执行错误）
/// - `IoError`: 1（I/O 错误）
/// - 其他错误: 1（一般错误）
///
/// # 示例
///
/// ```no_run
/// use watch::types::WatchError;
/// # fn example() {
/// let error = WatchError::ConfigError("Invalid config".to_string());
/// let exit_code = handle_error(error);
/// assert_eq!(exit_code, 1);
/// # }
/// ```
fn handle_error(error: WatchError) -> i32 {
    // 打印错误消息到 stderr
    eprintln!("watch: {}", error);

    // 根据错误类型返回适当的退出码
    match error {
        WatchError::ConfigError(_) => {
            // 配置错误：退出码 1
            1
        }
        WatchError::ExecuteError(_, _) => {
            // 命令执行错误：退出码 2
            2
        }
        WatchError::IoError(_) => {
            // I/O 错误：退出码 1
            1
        }
        WatchError::DisplayError(_) | WatchError::TerminalError(_, _) => {
            // 显示或终端错误：退出码 1
            1
        }
    }
}

/// 程序入口点
///
/// 执行流程：
/// 1. 收集命令行参数
/// 2. 使用 pico-args 解析参数并构建配置
/// 3. 处理帮助和版本选项
/// 4. 创建 WatchRunner
/// 5. 运行主循环
/// 6. 返回适当的退出码
///
/// # 退出码
///
/// - 0: 正常退出（用户中断）
/// - 1: 一般错误（配置错误、解析错误等）
/// - 3: 命令返回非零退出码（--errexit）
/// - 7: 输出发生变化（--chgexit）
/// - 8: 输出未发生变化（--equexit）
fn main() {
    // 收集命令行参数
    let args: Vec<String> = std::env::args().collect();

    // 使用新的 parse_args 函数解析参数
    let config = match parse_args(args) {
        Ok(config) => config,
        Err(e) => {
            // 处理特殊情况：帮助和版本
            if e == "help" {
                print_help();
                std::process::exit(0);
            } else if e == "version" {
                print_version();
                std::process::exit(0);
            } else {
                // 其他解析错误
                eprintln!("watch: {}", e);
                eprintln!();
                println!("Usage:");
                println!(" watch [options] command");
                println!();
                std::process::exit(1);
            }
        }
    };

    // 创建 WatchRunner
    let mut runner = match WatchRunner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            let exit_code = handle_error(e);
            std::process::exit(exit_code);
        }
    };

    // 运行主循环
    let exit_code = match runner.run() {
        Ok(code) => code,
        Err(e) => handle_error(e),
    };

    // 退出程序
    std::process::exit(exit_code);
}
