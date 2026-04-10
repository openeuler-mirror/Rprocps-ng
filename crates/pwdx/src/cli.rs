//! 命令行参数解析模块
//!
//! 本模块使用 clap 库解析 pwdx 命令的命令行参数。
//! 配置 `disable_help_flag=true` 和 `disable_version_flag=true` 以对齐上游帮助格式。
//!
//! # 示例
//!
//! ```no_run
//! use pwdx::cli;
//!
//! if let Ok(cli) = cli::parse() {
//!     if cli.help {
//!         cli::print_help();
//!     }
//! }
//! ```

use pico_args::Arguments;

/// pwdx 命令行参数
///
/// 显示指定进程的当前工作目录。
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// 显示帮助信息
    pub help: bool,

    /// 显示版本信息
    pub version: bool,

    /// 进程 ID 列表
    pub pids: Vec<i32>,
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Cli`] 结构。
/// 如果解析失败，返回格式化的错误信息。
pub fn parse() -> Result<Cli, String> {
    let mut args = Arguments::from_env();
    let help = args.contains(["-h", "--help"]);
    let version = args.contains(["-V", "--version"]);
    
    // 获取剩余的参数作为 PIDs
    let remaining = args.finish();
    let mut pids = Vec::new();
    
    for arg in remaining {
        let arg_str = arg.to_string_lossy();
        if arg_str.starts_with('-') && arg_str != "-" {
            if arg_str.starts_with("--") {
                return Err(format!("pwdx: unrecognized option '{}'", arg_str));
            } else {
                let short = arg_str.trim_start_matches('-').chars().next().unwrap_or(' ');
                return Err(format!("pwdx: invalid option -- '{}'", short));
            }
        }
        
        match arg_str.parse::<i32>() {
            Ok(pid) => pids.push(pid),
            Err(_) => return Err(format!("pwdx: invalid process id: {}", arg_str)),
        }
    }

    Ok(Cli {
        help,
        version,
        pids,
    })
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

/// 打印版本信息
pub fn print_version() {
    println!("pwdx from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        let mut full_args: Vec<std::ffi::OsString> = vec!["pwdx".into()];
        full_args.extend(args.iter().map(|&s| s.into()));
        
        let mut pico_args = pico_args::Arguments::from_vec(full_args.into_iter().skip(1).collect());
        let help = pico_args.contains(["-h", "--help"]);
        let version = pico_args.contains(["-V", "--version"]);
        
        let remaining = pico_args.finish();
        let mut pids = Vec::new();
        
        for arg in remaining {
            let arg_str = arg.to_string_lossy();
            if arg_str.starts_with('-') && arg_str != "-" {
                if arg_str.starts_with("--") {
                    return Err(format!("pwdx: unrecognized option '{}'", arg_str));
                } else {
                    let short = arg_str.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("pwdx: invalid option -- '{}'", short));
                }
            }
            
            match arg_str.parse::<i32>() {
                Ok(pid) => pids.push(pid),
                Err(_) => return Err(format!("pwdx: invalid process id: {}", arg_str)),
            }
        }

        Ok(Cli {
            help,
            version,
            pids,
        })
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
        assert!(error.contains("pwdx: invalid process id"));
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
