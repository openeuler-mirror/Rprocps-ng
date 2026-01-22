//! 命令行参数解析模块
//!
//! 本模块使用 clap 库解析 pwdx 命令的命令行参数。
//! 配置 `disable_help_flag=true` 和 `disable_version_flag=true` 以对齐上游帮助格式。
//!
//! # 示例
//!
//! ```no_run
//! use clap::Parser;
//! use pwdx::cli::Cli;
//!
//! let cli = Cli::parse();
//! if cli.help {
//!     pwdx::cli::print_help();
//! }
//! ```

use clap::Parser;

/// pwdx 命令行参数
///
/// 显示指定进程的当前工作目录。
/// 使用 clap derive 宏定义，设置 `disable_help_flag = true` 和 `disable_version_flag = true`
/// 以对齐上游帮助格式。
#[derive(Parser, Debug, Clone)]
#[command(
    name = "pwdx",
    version,
    about = "report current working directory of a process",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 进程 ID 列表
    #[arg(value_name = "pid", required = false)]
    pub pids: Vec<i32>,
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Cli`] 结构。
/// 如果解析失败，返回格式化的错误信息。
///
/// # 返回值
///
/// 成功时返回 `Ok(Cli)`，失败时返回 `Err(String)` 包含错误信息
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// match cli::parse() {
///     Ok(cli) => {
///         if cli.help {
///             cli::print_help();
///         }
///     }
///     Err(e) => {
///         eprintln!("{}", e);
///         std::process::exit(1);
///     }
/// }
/// ```
pub fn parse() -> Result<Cli, String> {
    match Cli::try_parse() {
        Ok(cli) => Ok(cli),
        Err(e) => {
            // 将 clap 错误转换为原生 pwdx 格式
            let error_msg = format_clap_error(&e);
            Err(error_msg)
        }
    }
}

/// 将 clap 错误格式化为原生 pwdx 格式
///
/// 将 clap 的错误信息转换为与原生 pwdx 一致的格式。
///
/// # 参数
///
/// * `error` - clap 解析错误
///
/// # 返回值
///
/// 返回格式化后的错误信息字符串
fn format_clap_error(error: &clap::Error) -> String {
    use clap::error::ErrorKind;

    match error.kind() {
        ErrorKind::ValueValidation => {
            // 提取无效的值
            let error_str = error.to_string();
            if let Some(value) = extract_invalid_value(&error_str) {
                format!("pwdx: invalid process id: {}", value)
            } else {
                "pwdx: invalid process id".to_string()
            }
        }
        _ => {
            // 其他错误保持 clap 的默认格式
            error.to_string()
        }
    }
}

/// 从 clap 错误信息中提取无效的值
///
/// 解析 clap 的错误信息，提取出用户输入的无效值。
///
/// # 参数
///
/// * `error_str` - clap 错误信息字符串
///
/// # 返回值
///
/// 如果找到无效值则返回 `Some(value)`，否则返回 `None`
fn extract_invalid_value(error_str: &str) -> Option<String> {
    // clap 的错误格式通常是: "error: invalid value 'abc' for ..."
    if let Some(start) = error_str.find('\'') {
        if let Some(end) = error_str[start + 1..].find('\'') {
            return Some(error_str[start + 1..start + 1 + end].to_string());
        }
    }
    None
}

/// 打印帮助信息到标准输出
///
/// 显示 pwdx 命令的使用说明和所有可用选项。
/// 格式完全对齐 procps-ng pwdx --help 的输出。
/// 用于 -h/--help 选项，输出到标准输出流。
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// cli::print_help();
/// ```
pub fn print_help() {
    print_help_to(std::io::stdout());
}

/// 打印帮助信息到标准错误
///
/// 显示 pwdx 命令的使用说明和所有可用选项。
/// 用于错误情况（如无参数），输出到标准错误流。
pub fn print_help_to_stderr() {
    print_help_to(std::io::stderr());
}

/// 打印帮助信息到指定的输出流
///
/// 内部函数，用于测试和灵活输出。
///
/// # 参数
///
/// * `writer` - 输出流
fn print_help_to<W: std::io::Write>(mut writer: W) {
    let lines = [
        "",
        "Usage:",
        " pwdx [options] pid...",
        "",
        "Options:",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see pwdx(1).",
    ];
    for line in lines {
        let _ = writeln!(writer, "{line}");
    }
}

/// 打印版本信息到标准输出
///
/// 显示 pwdx 命令的版本信息。
/// 使用 clap 的默认格式：`pwdx {version}`
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// cli::print_version();
/// ```
pub fn print_version() {
    println!("pwdx {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, clap::Error> {
        let mut full_args = vec!["pwdx"];
        full_args.extend(args);
        Cli::try_parse_from(full_args)
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_cli_default_values() {
        let cli = parse_args(&[]).unwrap();
        assert!(!cli.help);
        assert!(!cli.version);
        assert!(cli.pids.is_empty());
    }

    // ==================== -h/--help 选项测试 ====================

    #[test]
    fn test_help_short() {
        let cli = parse_args(&["-h"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_help_long() {
        let cli = parse_args(&["--help"]).unwrap();
        assert!(cli.help);
    }

    // ==================== -V/--version 选项测试 ====================

    #[test]
    fn test_version_short() {
        let cli = parse_args(&["-V"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_version_long() {
        let cli = parse_args(&["--version"]).unwrap();
        assert!(cli.version);
    }

    // ==================== PID 参数测试 ====================

    #[test]
    fn test_single_pid() {
        let cli = parse_args(&["1234"]).unwrap();
        assert_eq!(cli.pids, vec![1234]);
    }

    #[test]
    fn test_multiple_pids() {
        let cli = parse_args(&["1234", "5678", "9012"]).unwrap();
        assert_eq!(cli.pids, vec![1234, 5678, 9012]);
    }

    #[test]
    fn test_pid_with_help() {
        let cli = parse_args(&["-h", "1234"]).unwrap();
        assert!(cli.help);
        assert_eq!(cli.pids, vec![1234]);
    }

    #[test]
    fn test_pid_with_version() {
        let cli = parse_args(&["-V", "1234"]).unwrap();
        assert!(cli.version);
        assert_eq!(cli.pids, vec![1234]);
    }

    // ==================== 无效选项测试 ====================

    #[test]
    fn test_invalid_option() {
        let result = parse_args(&["--invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_short_option() {
        let result = parse_args(&["-x"]);
        assert!(result.is_err());
    }

    // ==================== 无效 PID 测试 ====================

    #[test]
    fn test_invalid_pid_string() {
        let result = parse_args(&["abc"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_pid_negative() {
        let result = parse_args(&["-123"]);
        // 负数会被解析为选项，应该失败
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_pid_float() {
        let result = parse_args(&["123.45"]);
        assert!(result.is_err());
    }

    // ==================== 错误格式化测试 ====================

    #[test]
    fn test_format_invalid_pid_error() {
        let result = parse_args(&["abc"]);
        assert!(result.is_err());
        let error = result.unwrap_err();
        let error_msg = format_clap_error(&error);
        assert!(error_msg.contains("pwdx: invalid process id"));
    }

    #[test]
    fn test_extract_invalid_value() {
        let error_str = "error: invalid value 'abc' for '[pid]...'";
        let value = extract_invalid_value(error_str);
        assert_eq!(value, Some("abc".to_string()));
    }

    #[test]
    fn test_extract_invalid_value_no_quotes() {
        let error_str = "error: some other error";
        let value = extract_invalid_value(error_str);
        assert_eq!(value, None);
    }

    // ==================== 辅助函数测试 ====================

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
}
