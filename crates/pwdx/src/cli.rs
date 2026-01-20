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
///
/// # 返回值
///
/// 返回解析后的 `Cli` 结构
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// let cli = cli::parse();
/// if cli.help {
///     cli::print_help();
/// }
/// ```
pub fn parse() -> Cli {
    Cli::parse()
}

/// 打印帮助信息到标准输出
///
/// 显示 pwdx 命令的使用说明和所有可用选项。
/// 格式完全对齐 procps-ng pwdx --help 的输出。
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// cli::print_help();
/// ```
pub fn print_help() {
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
        println!("{line}");
    }
}

/// 打印版本信息到标准输出
///
/// 显示 pwdx 命令的版本信息。
/// 格式对齐 procps-ng：`pwdx from procps-ng {version}`
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::cli;
///
/// cli::print_version();
/// ```
pub fn print_version() {
    println!("pwdx from procps-ng {}", env!("CARGO_PKG_VERSION"));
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
