//! 命令行参数解析模块
//!
//! 本模块使用 clap 库解析 tload 命令的所有命令行参数。
//!
//! # 支持的选项
//!
//! - `-d, --delay <secs>`: 更新延迟（秒），默认 5 秒
//! - `-s, --scale <num>`: 垂直缩放因子，默认 1
//! - `[tty]`: 可选的 TTY 设备路径
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息

use pico_args::Arguments;

/// 图形化显示系统负载平均值
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// 更新延迟（秒）
    pub delay: u64,

    /// 垂直缩放因子
    pub scale: Option<u32>,

    /// TTY 设备路径
    pub tty: Option<String>,

    /// 显示帮助信息
    pub help: bool,

    /// 显示版本信息
    pub version: bool,
}

impl Cli {
    /// 解析命令行参数
    ///
    /// # 返回值
    ///
    /// 解析后的 Cli 结构体
    pub fn parse_args() -> Self {
        match Self::try_parse_from(std::env::args_os()) {
            Ok(cli) => cli,
            Err(e) => {
                eprintln!("{}", e);
                print_help_to_stderr();
                std::process::exit(1);
            }
        }
    }

    /// 从迭代器解析参数（用于测试）
    pub fn try_parse_from<I, T>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut args: Vec<std::ffi::OsString> = iter.into_iter().map(Into::into).collect();
        if !args.is_empty() {
            args.remove(0);
        }
        let mut pico_args = Arguments::from_vec(args);

        let help = pico_args.contains(["-h", "--help"]);
        let version = pico_args.contains(["-V", "--version"]);

        let mut check_args = pico_args.clone();
        let _ = check_args.opt_value_from_str::<_, String>(["-d", "--delay"]);
        let _ = check_args.opt_value_from_str::<_, String>(["-s", "--scale"]);
        // 任何剩下的带有 '-' 的参数都被认为是未识别选项
        for arg in check_args.finish().iter() {
            let arg_str = arg.to_string_lossy();
            if arg_str.starts_with('-') && arg_str != "-" {
                if arg_str.starts_with("--") {
                    return Err(format!("tload: unrecognized option '{}'", arg_str));
                } else {
                    let short = arg_str.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("tload: invalid option -- '{}'", short));
                }
            }
        }
        // 由于 pico_args 解析失败或者遇到不认识的参数都会抛出，这里如果遇到错误，我们只抛出第一个解析到的错误
        let delay = match pico_args.opt_value_from_str::<_, u64>(["-d", "--delay"]) {
            Ok(val) => val.unwrap_or(5),
            Err(pico_args::Error::OptionWithoutAValue(key)) => {
                let short = key.strip_prefix("-").unwrap_or(key).chars().next().unwrap_or(' ');
                return Err(format!("tload: option requires an argument -- '{}'", short));
            }
            Err(pico_args::Error::Utf8ArgumentParsingFailed { value, .. }) => {
                if value.starts_with("--") {
                    return Err(format!("tload: unrecognized option '{}'", value));
                } else if value.starts_with("-") {
                    let short = value.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("tload: invalid option -- '{}'", short));
                }
                return Err(format!("tload: invalid delay value: {}", value));
            }
            Err(_) => return Err("tload: failed to parse argument".to_string()),
        };

        let scale = match pico_args.opt_value_from_str::<_, u32>(["-s", "--scale"]) {
            Ok(val) => val,
            Err(pico_args::Error::OptionWithoutAValue(key)) => {
                let short = key.strip_prefix("-").unwrap_or(key).chars().next().unwrap_or(' ');
                return Err(format!("tload: option requires an argument -- '{}'", short));
            }
            Err(pico_args::Error::Utf8ArgumentParsingFailed { value, .. }) => {
                if value.starts_with("--") {
                    return Err(format!("tload: unrecognized option '{}'", value));
                } else if value.starts_with("-") {
                    let short = value.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("tload: invalid option -- '{}'", short));
                }
                return Err(format!("tload: invalid scale value: {}", value));
            }
            Err(_) => return Err("tload: failed to parse argument".to_string()),
        };

        let mut tty = None;
        let remaining = pico_args.finish();
        for arg in remaining.iter() {
            let arg_str = arg.to_string_lossy();
            if arg_str.starts_with('-') && arg_str != "-" {
                if arg_str.starts_with("--") {
                    return Err(format!("tload: unrecognized option '{}'", arg_str));
                } else {
                    let short = arg_str.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("tload: invalid option -- '{}'", short));
                }
            } else {
                if tty.is_none() {
                    tty = Some(arg_str.into_owned());
                } else {
                    return Err("tload: too many arguments".to_string());
                }
            }
        }

        Ok(Self {
            delay,
            scale,
            tty,
            help,
            version,
        })
    }

    /// 处理版本选项
    ///
    /// 如果用户指定了 -V 或 --version，打印版本信息并退出
    pub fn handle_version(&self) {
        if self.version {
            print_version();
            std::process::exit(0);
        }
    }

    /// 处理帮助选项
    ///
    /// 如果用户指定了 -h 或 --help，打印帮助信息并退出
    pub fn handle_help(&self) {
        if self.help {
            print_help();
            std::process::exit(0);
        }
    }
}

/// 打印帮助信息到标准输出
///
/// 格式完全对齐 procps-ng tload 的输出
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " tload [options] [tty]",
        "",
        "Options:",
        " -d, --delay <secs>  update delay in seconds",
        " -s, --scale <num>   vertical scale",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see tload(1).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印帮助信息到标准错误
///
/// 用于错误情况下显示帮助信息
pub fn print_help_to_stderr() {
    let lines = [
        "",
        "Usage:",
        " tload [options] [tty]",
        "",
        "Options:",
        " -d, --delay <secs>  update delay in seconds",
        " -s, --scale <num>   vertical scale",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see tload(1).",
    ];
    for line in lines {
        eprintln!("{line}");
    }
}

/// 打印版本信息到标准输出
pub fn print_version() {
    println!("tload from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        let mut full_args = vec!["tload"];
        full_args.extend(args);
        Cli::try_parse_from(full_args)
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_cli_default_values() {
        let cli = parse_args(&[]).unwrap();
        assert_eq!(cli.delay, 5);
        assert!(cli.scale.is_none());
        assert!(cli.tty.is_none());
        assert!(!cli.help);
        assert!(!cli.version);
    }

    // ==================== -d/--delay 选项测试 ====================

    #[test]
    fn test_delay_short() {
        let cli = parse_args(&["-d", "10"]).unwrap();
        assert_eq!(cli.delay, 10);
    }

    #[test]
    fn test_delay_long() {
        let cli = parse_args(&["--delay", "3"]).unwrap();
        assert_eq!(cli.delay, 3);
    }

    #[test]
    fn test_delay_custom_value() {
        let cli = parse_args(&["-d", "15"]).unwrap();
        assert_eq!(cli.delay, 15);
    }

    // ==================== -s/--scale 选项测试 ====================

    #[test]
    fn test_scale_short() {
        let cli = parse_args(&["-s", "2"]).unwrap();
        assert_eq!(cli.scale, Some(2));
    }

    #[test]
    fn test_scale_long() {
        let cli = parse_args(&["--scale", "5"]).unwrap();
        assert_eq!(cli.scale, Some(5));
    }

    #[test]
    fn test_scale_large_value() {
        let cli = parse_args(&["-s", "100"]).unwrap();
        assert_eq!(cli.scale, Some(100));
    }

    // ==================== TTY 位置参数测试 ====================

    #[test]
    fn test_tty_argument() {
        let cli = parse_args(&["/dev/tty1"]).unwrap();
        assert_eq!(cli.tty, Some("/dev/tty1".to_string()));
    }

    #[test]
    fn test_tty_with_options() {
        let cli = parse_args(&["-d", "2", "/dev/tty2"]).unwrap();
        assert_eq!(cli.delay, 2);
        assert_eq!(cli.tty, Some("/dev/tty2".to_string()));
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

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_delay_and_scale() {
        let cli = parse_args(&["-d", "2", "-s", "3"]).unwrap();
        assert_eq!(cli.delay, 2);
        assert_eq!(cli.scale, Some(3));
    }

    #[test]
    fn test_all_options() {
        let cli = parse_args(&["-d", "1", "-s", "10", "/dev/tty3"]).unwrap();
        assert_eq!(cli.delay, 1);
        assert_eq!(cli.scale, Some(10));
        assert_eq!(cli.tty, Some("/dev/tty3".to_string()));
    }

    #[test]
    fn test_long_options_combined() {
        let cli = parse_args(&["--delay", "4", "--scale", "2"]).unwrap();
        assert_eq!(cli.delay, 4);
        assert_eq!(cli.scale, Some(2));
    }

    #[test]
    fn test_mixed_short_long_options() {
        let cli = parse_args(&["-d", "3", "--scale", "5"]).unwrap();
        assert_eq!(cli.delay, 3);
        assert_eq!(cli.scale, Some(5));
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_invalid_delay_not_number() {
        let result = parse_args(&["-d", "abc"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_scale_not_number() {
        let result = parse_args(&["-s", "xyz"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_delay_value() {
        let result = parse_args(&["-d"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_scale_value() {
        let result = parse_args(&["-s"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_option() {
        let result = parse_args(&["--unknown"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_short_option() {
        let result = parse_args(&["-x"]);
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

    #[test]
    fn test_parse_args_function() {
        // 测试 Cli::parse_args 方法存在且可调用
        let _ = Cli::parse_args;
    }

    #[test]
    fn test_handle_version_method() {
        let cli = Cli {
            delay: 5,
            scale: Some(1),
            tty: None,
            help: false,
            version: false,
        };
        // 不会退出，因为 version 为 false
        cli.handle_version();
    }

    #[test]
    fn test_handle_help_method() {
        let cli = Cli {
            delay: 5,
            scale: Some(1),
            tty: None,
            help: false,
            version: false,
        };
        // 不会退出，因为 help 为 false
        cli.handle_help();
    }
}
