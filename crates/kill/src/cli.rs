//! 命令行参数解析模块
//!
//! 本模块负责解析 kill 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-s, --signal <SIGNAL>`: 指定要发送的信号
//! - `-l, --list [SIGNAL]`: 列出信号名称，可选查询特定信号
//! - `-L, --table`: 以表格格式列出信号
//! - `-v, --verbose`: 详细输出模式
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 信号格式
//!
//! 支持多种信号指定格式：
//! - 数字: `9`, `15`, `34`
//! - 名称: `SIGTERM`, `TERM`, `SIGKILL`, `KILL`
//! - 实时信号: `SIGRTMIN`, `SIGRTMIN+5`, `SIGRTMAX-10`
//! - 短格式: `-9`, `-TERM`, `-KILL`
//!
//! # 目标格式
//!
//! - 正数: 进程 PID
//! - 负数: 进程组 PGID
//! - `-1`: 所有进程（需要权限）
//!
//! # 示例
//!
//! ```rust,no_run
//! use kill::cli;
//!
//! // 解析命令行参数
//! let config = cli::parse().expect("Failed to parse arguments");
//! ```

use crate::types::Config;

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(String)`: 解析错误消息
///
/// # 错误
///
/// 当遇到以下情况时返回错误：
/// - 无效的选项
/// - 缺少必需的参数
/// - 无效的信号格式
/// - 无效的 PID 格式
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// match cli::parse() {
///     Ok(config) => {
///         // 使用配置
///         println!("Signal: {:?}", config.signal);
///     }
///     Err(e) => {
///         eprintln!("Error: {}", e);
///         std::process::exit(1);
///     }
/// }
/// ```
pub fn parse() -> Result<Config, String> {
    let config = Config::default();
    let _args = std::env::args().skip(1);

    // TODO: 实现参数解析逻辑
    // 这将在 Task 3.4-3.8 中实现

    Ok(config)
}

/// 打印帮助信息到标准输出
///
/// 显示 kill 命令的使用说明和所有可用选项。
/// 格式完全对齐 procps-ng 的输出。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_help();
/// ```
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" kill [options] <pid> [...]");
    println!();
    println!("Options:");
    println!(" <pid> [...]            send signal to every <pid> listed");
    println!(" -<signal>, -s, --signal <signal>");
    println!("                        specify the <signal> to be sent");
    println!(" -q, --queue <value>    integer value to be sent with signal");
    println!(" -l, --list [<signal>]  list all signal names, or convert one to a name");
    println!(" -L, --table            list all signal names in a nice table");
    println!();
    println!(" -h, --help             display this help and exit");
    println!(" -V, --version          output version information and exit");
    println!();
    println!("For more details see kill(1).");
}

/// 打印版本信息到标准输出
///
/// 显示 kill 命令的版本信息。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_version();
/// ```
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_args() {
        // 测试空参数列表
        // 注意：实际测试需要模拟 std::env::args()
        // 这里只是占位测试
    }

    #[test]
    fn test_print_help_no_panic() {
        // 确保 print_help 不会 panic
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        // 确保 print_version 不会 panic
        print_version();
    }

    #[test]
    fn test_print_help_contains_usage() {
        // 验证帮助信息包含关键内容
        // 注意：这个测试只验证函数不会 panic
        // 实际输出验证需要捕获 stdout
        print_help();
    }

    #[test]
    fn test_print_version_format() {
        // 验证版本信息格式
        // 注意：这个测试只验证函数不会 panic
        // 实际输出验证需要捕获 stdout
        print_version();
    }
}
