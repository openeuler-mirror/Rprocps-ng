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

use clap::Parser;

/// 显示内核 slab 缓存实时信息
#[derive(Parser, Debug, Clone)]
#[command(
    name = "slabtop",
    version,
    about = "display kernel slab cache information in real time",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 刷新间隔（秒）
    #[arg(
        short = 'd',
        long = "delay",
        value_name = "secs",
        allow_hyphen_values = true
    )]
    pub delay: Option<f64>,

    /// 排序键
    ///
    /// 有效值：
    /// - a: 活跃对象数
    /// - b: 每 slab 对象数
    /// - c: 缓存大小
    /// - l: slab 数
    /// - v: 活跃 slab 数
    /// - n: 名称
    /// - o: 对象数（默认）
    /// - p: 每 slab 页数
    /// - s: 对象大小
    /// - u: 使用率
    #[arg(short = 's', long = "sort", value_name = "char")]
    pub sort: Option<char>,

    /// 一次性模式，显示后退出
    #[arg(short = 'o', long = "once")]
    pub once: bool,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

impl Cli {
    /// 解析命令行参数
    ///
    /// # 返回值
    ///
    /// 解析后的 Cli 结构体
    pub fn parse_args() -> Self {
        Self::parse()
    }
}

/// 解析命令行参数
///
/// 这是模块级别的便捷函数，等同于 `Cli::parse_args()`。
///
/// # 错误处理
///
/// 当参数解析失败时，会输出错误信息和帮助文本到标准错误，然后以退出码 1 退出。
/// 这与原生 procps-ng slabtop 的行为一致。
pub fn parse() -> Cli {
    match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;

            // 提取 clap 错误信息中的核心错误描述
            let error_msg = extract_error_message(&e);
            eprintln!("slabtop: {}", error_msg);

            // 只在特定错误类型时输出帮助信息
            // ValueValidation 错误（如非数字延迟值）不输出帮助信息
            match e.kind() {
                ErrorKind::ValueValidation => {
                    // 不输出帮助信息
                }
                _ => {
                    // 其他错误输出帮助信息
                    eprintln!();
                    print_help_to_stderr();
                }
            }

            std::process::exit(1);
        }
    }
}

/// 从 clap 错误中提取核心错误信息
///
/// 将 clap 的错误信息转换为与原生 slabtop 一致的格式
fn extract_error_message(error: &clap::Error) -> String {
    use clap::error::ErrorKind;

    // 获取错误字符串用于调试和匹配
    let error_str = error.to_string();

    match error.kind() {
        ErrorKind::ValueValidation => {
            // 处理值验证错误（如非数字的延迟值）
            if error_str.contains("--delay") || error_str.contains("-d") {
                // 提取无效的值
                if let Some(value) = extract_invalid_value(&error_str) {
                    return format!("illegal delay: '{}'", value);
                }
            }
            error_str
        }
        ErrorKind::InvalidValue => {
            // clap 将缺少参数值视为 InvalidValue
            if error_str.contains("--delay") {
                return "option requires an argument -- 'd'".to_string();
            } else if error_str.contains("--sort") {
                return "option requires an argument -- 's'".to_string();
            }
            error_str
        }
        ErrorKind::MissingRequiredArgument => {
            // 从错误信息中提取选项名称
            if error_str.contains("--delay") {
                return "option requires an argument -- 'd'".to_string();
            } else if error_str.contains("--sort") {
                return "option requires an argument -- 's'".to_string();
            }
            "missing required argument".to_string()
        }
        ErrorKind::UnknownArgument => {
            // 处理未知参数的情况
            // 提取选项名称并格式化为 GNU 风格错误信息
            if let Some(arg) = extract_unknown_argument(&error_str) {
                if arg.starts_with("--") {
                    // 长选项：unrecognized option '--xxx'
                    return format!("unrecognized option '{}'", arg);
                } else if arg.starts_with('-') && arg.len() == 2 {
                    // 短选项：invalid option -- 'x'
                    let opt_char = arg.chars().nth(1).unwrap();
                    return format!("invalid option -- '{}'", opt_char);
                }
            }
            error_str
        }
        _ => {
            // 其他错误保持原样
            error_str
        }
    }
}

/// 从 clap 错误信息中提取未知参数
///
/// 从类似 "error: unexpected argument '-x' found" 的错误信息中提取 '-x'
fn extract_unknown_argument(error_str: &str) -> Option<String> {
    // 查找单引号或双引号包围的参数
    if let Some(start) = error_str.find('\'') {
        if let Some(end) = error_str[start + 1..].find('\'') {
            return Some(error_str[start + 1..start + 1 + end].to_string());
        }
    }
    None
}

/// 从 clap 错误信息中提取无效的值
///
/// 从类似 "invalid value 'abc' for '--delay <secs>'" 的错误信息中提取 'abc'
fn extract_invalid_value(error_str: &str) -> Option<String> {
    // 查找 "invalid value" 后的第一个单引号包围的值
    if let Some(pos) = error_str.find("invalid value") {
        let remaining = &error_str[pos..];
        if let Some(start) = remaining.find('\'') {
            if let Some(end) = remaining[start + 1..].find('\'') {
                return Some(remaining[start + 1..start + 1 + end].to_string());
            }
        }
    }
    None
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

/// 打印版本信息到标准输出
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, clap::Error> {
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
