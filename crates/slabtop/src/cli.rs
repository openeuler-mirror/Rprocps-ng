//! 命令行参数解析模块
//!
//! 本模块负责解析 slabtop 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-d, --delay <secs>`: 刷新间隔（秒），默认 3 秒
//! - `-s, --sort <char>`: 排序键（a/b/c/l/v/n/o/p/s/u），默认 o
//! - `-o, --once`: 一次性模式，显示后退出
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息

use pico_args::Arguments;

/// 显示内核 slab 缓存实时信息
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// 刷新间隔（秒）
    pub delay: Option<f64>,

    /// 排序键
    pub sort: Option<char>,

    /// 一次性模式，显示后退出
    pub once: bool,

    /// 显示帮助信息
    pub help: bool,

    /// 显示版本信息
    pub version: bool,
}

impl Cli {
    /// 解析命令行参数
    pub fn parse_args() -> Self {
        match Self::try_parse_from(std::env::args_os()) {
            Ok(cli) => cli,
            Err(e) => {
                eprintln!("slabtop: {}", e);
                // 这里为了简便，如果不是非法延迟值错误就打印帮助信息
                if !e.starts_with("illegal delay") {
                    eprintln!();
                    print_help_to_stderr();
                }
                std::process::exit(1);
            }
        }
    }

    /// 内部解析函数（供测试和主函数调用）
    pub fn try_parse_from<I, T>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut args: Vec<std::ffi::OsString> = iter.into_iter().map(Into::into).collect();
        if !args.is_empty() {
            args.remove(0); // 移除程序名
        }
        let mut pico_args = Arguments::from_vec(args);

        let help = pico_args.contains(["-h", "--help"]);
        let version = pico_args.contains(["-V", "--version"]);
        let once = pico_args.contains(["-o", "--once"]);

        // 处理选项参数
        let mut delay: Option<f64> = None;
        let delay_opt: Result<Option<String>, _> = pico_args.opt_value_from_str(["-d", "--delay"]);
        match delay_opt {
            Ok(Some(s)) => {
                match s.parse::<f64>() {
                    Ok(v) => delay = Some(v),
                    Err(_) => return Err(format!("illegal delay: '{}'", s)),
                }
            }
            Ok(None) => {}
            Err(pico_args::Error::OptionWithoutAValue(_)) => {
                return Err("option requires an argument -- 'd'".to_string());
            }
            Err(e) => return Err(e.to_string()),
        }

        let mut sort: Option<char> = None;
        let sort_opt: Result<Option<String>, _> = pico_args.opt_value_from_str(["-s", "--sort"]);
        match sort_opt {
            Ok(Some(s)) => {
                sort = s.chars().next();
            }
            Ok(None) => {}
            Err(pico_args::Error::OptionWithoutAValue(_)) => {
                return Err("option requires an argument -- 's'".to_string());
            }
            Err(e) => return Err(e.to_string()),
        }

        // 检查是否有未识别的参数
        let remaining = pico_args.finish();
        for arg in remaining {
            let arg_str = arg.to_string_lossy();
            if arg_str.starts_with("--") {
                return Err(format!("unrecognized option '{}'", arg_str));
            } else if arg_str.starts_with('-') && arg_str.len() == 2 {
                let opt_char = arg_str.chars().nth(1).unwrap();
                return Err(format!("invalid option -- '{}'", opt_char));
            } else if arg_str == "-d" || arg_str == "--delay" {
                return Err("option requires an argument -- 'd'".to_string());
            } else if arg_str == "-s" || arg_str == "--sort" {
                return Err("option requires an argument -- 's'".to_string());
            } else {
                return Err(format!("unrecognized argument '{}'", arg_str));
            }
        }

        Ok(Self {
            delay,
            sort,
            once,
            help,
            version,
        })
    }
}

pub fn parse() -> Cli {
    Cli::parse_args()
}

/// 打印帮助信息到标准输出
///
/// 格式完全对齐 procps-ng slabtop 的输出
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " slabtop [options]",
        "",
        "Options:",
        " -d, --delay <secs>  delay updates",
        " -o, --once          only display once, then exit",
        " -s, --sort <char>   specify sort criteria by character (see below)",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "The following are valid sort criteria:",
        " a: sort by number of active objects",
        " b: sort by objects per slab",
        " c: sort by cache size",
        " l: sort by number of slabs",
        " v: sort by (non display) number of active slabs",
        " n: sort by name",
        " o: sort by number of objects (the default)",
        " p: sort by (non display) pages per slab",
        " s: sort by object size",
        " u: sort by cache utilization",
        "",
        "For more details see slabtop(1).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印帮助信息到标准错误
///
/// 用于错误处理场景，格式与 print_help() 相同但输出到 stderr
fn print_help_to_stderr() {
    let lines = [
        "Usage:",
        " slabtop [options]",
        "",
        "Options:",
        " -d, --delay <secs>  delay updates",
        " -o, --once          only display once, then exit",
        " -s, --sort <char>   specify sort criteria by character (see below)",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "The following are valid sort criteria:",
        " a: sort by number of active objects",
        " b: sort by objects per slab",
        " c: sort by cache size",
        " l: sort by number of slabs",
        " v: sort by (non display) number of active slabs",
        " n: sort by name",
        " o: sort by number of objects (the default)",
        " p: sort by (non display) pages per slab",
        " s: sort by object size",
        " u: sort by cache utilization",
        "",
        "For more details see slabtop(1).",
    ];
    for line in lines {
        eprintln!("{line}");
    }
}

/// 打印版本信息
pub fn print_version() {
    println!("slabtop from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;


    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        let mut full_args = vec!["slabtop"];
        full_args.extend(args);
        Cli::try_parse_from(full_args)
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_cli_default_values() {
        let cli = parse_args(&[]).unwrap();
        assert!(cli.delay.is_none());
        assert!(cli.sort.is_none());
        assert!(!cli.once);
        assert!(!cli.help);
        assert!(!cli.version);
    }

    // ==================== -d/--delay 选项测试 ====================

    #[test]
    fn test_delay_short() {
        let cli = parse_args(&["-d", "1.5"]).unwrap();
        assert_eq!(cli.delay, Some(1.5));
    }

    #[test]
    fn test_delay_long() {
        let cli = parse_args(&["--delay", "2.0"]).unwrap();
        assert_eq!(cli.delay, Some(2.0));
    }

    #[test]
    fn test_delay_integer() {
        let cli = parse_args(&["-d", "5"]).unwrap();
        assert_eq!(cli.delay, Some(5.0));
    }

    #[test]
    fn test_delay_small_value() {
        let cli = parse_args(&["-d", "0.1"]).unwrap();
        assert_eq!(cli.delay, Some(0.1));
    }

    // ==================== -s/--sort 选项测试 ====================

    #[test]
    fn test_sort_short_a() {
        let cli = parse_args(&["-s", "a"]).unwrap();
        assert_eq!(cli.sort, Some('a'));
    }

    #[test]
    fn test_sort_short_b() {
        let cli = parse_args(&["-s", "b"]).unwrap();
        assert_eq!(cli.sort, Some('b'));
    }

    #[test]
    fn test_sort_short_c() {
        let cli = parse_args(&["-s", "c"]).unwrap();
        assert_eq!(cli.sort, Some('c'));
    }

    #[test]
    fn test_sort_short_l() {
        let cli = parse_args(&["-s", "l"]).unwrap();
        assert_eq!(cli.sort, Some('l'));
    }

    #[test]
    fn test_sort_short_v() {
        let cli = parse_args(&["-s", "v"]).unwrap();
        assert_eq!(cli.sort, Some('v'));
    }

    #[test]
    fn test_sort_short_n() {
        let cli = parse_args(&["-s", "n"]).unwrap();
        assert_eq!(cli.sort, Some('n'));
    }

    #[test]
    fn test_sort_short_o() {
        let cli = parse_args(&["-s", "o"]).unwrap();
        assert_eq!(cli.sort, Some('o'));
    }

    #[test]
    fn test_sort_short_p() {
        let cli = parse_args(&["-s", "p"]).unwrap();
        assert_eq!(cli.sort, Some('p'));
    }

    #[test]
    fn test_sort_short_s() {
        let cli = parse_args(&["-s", "s"]).unwrap();
        assert_eq!(cli.sort, Some('s'));
    }

    #[test]
    fn test_sort_short_u() {
        let cli = parse_args(&["-s", "u"]).unwrap();
        assert_eq!(cli.sort, Some('u'));
    }

    #[test]
    fn test_sort_long() {
        let cli = parse_args(&["--sort", "c"]).unwrap();
        assert_eq!(cli.sort, Some('c'));
    }

    // ==================== -o/--once 选项测试 ====================

    #[test]
    fn test_once_short() {
        let cli = parse_args(&["-o"]).unwrap();
        assert!(cli.once);
    }

    #[test]
    fn test_once_long() {
        let cli = parse_args(&["--once"]).unwrap();
        assert!(cli.once);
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
    fn test_once_with_sort() {
        let cli = parse_args(&["-o", "-s", "c"]).unwrap();
        assert!(cli.once);
        assert_eq!(cli.sort, Some('c'));
    }

    #[test]
    fn test_delay_with_sort() {
        let cli = parse_args(&["-d", "1.0", "-s", "a"]).unwrap();
        assert_eq!(cli.delay, Some(1.0));
        assert_eq!(cli.sort, Some('a'));
    }

    #[test]
    fn test_all_options() {
        let cli = parse_args(&["-d", "2.5", "-s", "u", "-o"]).unwrap();
        assert_eq!(cli.delay, Some(2.5));
        assert_eq!(cli.sort, Some('u'));
        assert!(cli.once);
    }

    #[test]
    fn test_long_options_combined() {
        let cli = parse_args(&["--delay", "1.5", "--sort", "n", "--once"]).unwrap();
        assert_eq!(cli.delay, Some(1.5));
        assert_eq!(cli.sort, Some('n'));
        assert!(cli.once);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_invalid_delay() {
        let result = parse_args(&["-d", "invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_delay_value() {
        let result = parse_args(&["-d"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_sort_value() {
        let result = parse_args(&["-s"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_option() {
        let result = parse_args(&["--unknown"]);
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
    fn test_parse_function() {
        // 测试模块级 parse 函数存在且可调用
        // 注意：这里不实际调用，因为它会读取真实的命令行参数
        let _ = Cli::parse_args;
    }
}
