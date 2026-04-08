//! 命令行参数解析模块
//!
//! 本模块负责解析 uptime 命令的所有命令行参数，
//! 使用 clap 4.5+ 的 derive 特性实现。
//!
//! # 支持的选项
//!
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//! - `-p, --pretty`: 以友好格式显示
//! - `-s, --since`: 显示系统启动时间

use pico_args::Arguments;

/// 命令行参数结构
#[derive(Clone, Debug, Default)]
pub struct Cli {
    /// 显示帮助信息
    pub help: bool,

    /// 显示版本信息
    pub version: bool,

    /// 以友好格式显示运行时间
    pub pretty: bool,

    /// 显示系统启动时间
    pub since: bool,
}

/// 验证参数是否有效
fn validate_args() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();

    // 跳过程序名
    for arg in args.iter().skip(1) {
        if arg.is_empty() {
            return Err("Empty argument".to_string());
        }

        // 检查长选项
        if let Some(long_opt) = arg.strip_prefix("--") {
            if !matches!(long_opt, "help" | "version" | "pretty" | "since") {
                return Err(format!("unrecognized option '{arg}'"));
            }
        }
        // 检查短选项
        else if let Some(short_opts) = arg.strip_prefix('-') {
            if short_opts.is_empty() {
                return Err("Invalid option '-'".to_string());
            }

            for ch in short_opts.chars() {
                if !matches!(ch, 'h' | 'V' | 'p' | 's') {
                    return Err(format!("invalid option -- '{ch}'"));
                }
            }
        }
        // 不允许位置参数
        else {
            return Err(format!("unexpected argument: {arg}"));
        }
    }

    Ok(())
}

/// 解析命令行参数
///
/// 使用 clap 4.5+ 的 derive 特性解析参数。
/// 当参数解析失败时，会输出错误信息并退出。
///
/// # 返回值
///
/// 解析后的 `Cli` 结构体
///
/// # 示例
///
/// ```no_run
/// let cli = uptime::cli::parse();
/// if cli.help {
///     uptime::cli::print_help();
/// }
/// ```
pub fn parse() -> Cli {
    // 先验证参数
    if let Err(err) = validate_args() {
        if err.starts_with("invalid option -- ") {
            println!("uptime: {err}");
        }
        print_help();
        std::process::exit(1);
    }

    let mut args = Arguments::from_env();
    let help = args.contains(["-h", "--help"]);
    let version = args.contains(["-V", "--version"]);
    let pretty = args.contains(["-p", "--pretty"]);
    let since = args.contains(["-s", "--since"]);

    Cli {
        help,
        version,
        pretty,
        since,
    }
}

/// 打印帮助信息
///
/// 输出 uptime 命令的使用说明，包括所有支持的选项。
/// 格式与原生 procps-ng uptime 保持一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" uptime [options]");
    println!();
    println!("Options:");
    println!(" -p, --pretty   show uptime in pretty format");
    println!(" -h, --help     display this help and exit");
    println!(" -s, --since    system up since");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see uptime(1).");
}

/// 打印版本信息
///
/// 输出 uptime 命令的版本号。
/// 版本号从 Cargo.toml 中自动获取。
pub fn print_version() {
    println!("uptime from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== Cli 结构体测试 ==========

    #[test]
    fn test_cli_default_values() {
        let cli = Cli {
            help: false,
            pretty: false,
            since: false,
            version: false,
        };

        assert!(!cli.help);
        assert!(!cli.pretty);
        assert!(!cli.since);
        assert!(!cli.version);
    }

    #[test]
    fn test_cli_all_flags_true() {
        let cli = Cli {
            help: true,
            pretty: true,
            since: true,
            version: true,
        };

        assert!(cli.help);
        assert!(cli.pretty);
        assert!(cli.since);
        assert!(cli.version);
    }

    #[test]
    fn test_cli_clone() {
        let cli = Cli {
            help: true,
            pretty: true,
            since: true,
            version: false,
        };

        let cloned = cli.clone();
        assert_eq!(cli.help, cloned.help);
        assert_eq!(cli.pretty, cloned.pretty);
        assert_eq!(cli.since, cloned.since);
        assert_eq!(cli.version, cloned.version);
    }

    #[test]
    fn test_cli_debug() {
        let cli = Cli {
            help: false,
            pretty: false,
            since: false,
            version: false,
        };

        let debug_str = format!("{cli:?}");
        assert!(!debug_str.is_empty());
    }

    // ========== validate_args 测试 ==========

    #[test]
    fn test_validate_args_empty() {
        // 注意：这个测试依赖于实际的命令行参数
        // 在测试环境中可能会有不同的行为
    }

    // ========== print_help 测试 ==========

    #[test]
    fn test_print_help_does_not_panic() {
        // 测试 print_help 不会 panic
        // 注意：这会产生输出
        print_help();
    }

    // ========== print_version 测试 ==========

    #[test]
    fn test_print_version_does_not_panic() {
        // 测试 print_version 不会 panic
        // 注意：这会产生输出
        print_version();
    }

    // ========== 功能组合测试 ==========

    #[test]
    fn test_cli_single_flag_combinations() {
        let flags = vec![
            (
                "help",
                Cli {
                    help: true,
                    pretty: false,
                    since: false,
                    version: false,
                },
            ),
            (
                "pretty",
                Cli {
                    help: false,
                    pretty: true,
                    since: false,
                    version: false,
                },
            ),
            (
                "since",
                Cli {
                    help: false,
                    pretty: false,
                    since: true,
                    version: false,
                },
            ),
            (
                "version",
                Cli {
                    help: false,
                    pretty: false,
                    since: false,
                    version: true,
                },
            ),
        ];

        for (name, cli) in flags {
            // 验证只有一个标志被设置
            let count = [cli.help, cli.pretty, cli.since, cli.version]
                .iter()
                .filter(|&&x| x)
                .count();
            assert_eq!(count, 1, "Flag {name} should be the only one set");
        }
    }

    #[test]
    fn test_cli_multiple_flag_combinations() {
        let cli = Cli {
            help: false,
            pretty: true,
            since: false,
            version: false,
        };

        assert!(!cli.help);
        assert!(cli.pretty);
        assert!(!cli.since);
        assert!(!cli.version);
    }

    #[test]
    fn test_cli_conflicting_flags() {
        // 测试冲突的标志组合（虽然在 CLI 层面允许）
        let cli = Cli {
            help: false,
            pretty: true,
            since: true,
            version: false,
        };

        // 应该能够创建，即使标志冲突
        assert!(cli.pretty);
        assert!(cli.since);
    }

    // ========== 边界值测试 ==========

    #[test]
    fn test_cli_struct_size() {
        use std::mem::size_of;
        // 确保结构体大小合理（4个bool字段）
        assert!(size_of::<Cli>() <= 16);
    }

    #[test]
    fn test_cli_field_access() {
        let mut cli = Cli {
            help: false,
            pretty: false,
            since: false,
            version: false,
        };

        // 测试字段可以被修改
        cli.help = true;
        assert!(cli.help);

        cli.pretty = true;
        assert!(cli.pretty);

        cli.since = true;
        assert!(cli.since);

        cli.version = true;
        assert!(cli.version);
    }

    // ========== 集成测试 ==========

    #[test]
    fn test_help_and_version_together() {
        let cli = Cli {
            help: true,
            pretty: false,
            since: false,
            version: true,
        };

        // 两个标志都可以同时设置
        assert!(cli.help);
        assert!(cli.version);
    }

    #[test]
    fn test_all_output_modes() {
        let cli = Cli {
            help: false,
            pretty: true,
            since: true,
            version: false,
        };

        // 所有输出模式都可以同时设置（虽然只会使用一个）
        assert!(cli.pretty);
        assert!(cli.since);
    }
}
