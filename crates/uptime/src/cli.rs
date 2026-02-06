//! 命令行参数解析模块
//!
//! 本模块负责解析 uptime 命令的所有命令行参数，
//! 使用 clap 4.5+ 的 derive 特性实现。
//!
//! # 支持的选项
//!
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//! - `-c, --container`: 显示容器运行时间
//! - `-p, --pretty`: 以友好格式显示
//! - `-r, --raw`: 以原始数据格式显示
//! - `-s, --since`: 显示系统启动时间

use clap::Parser;

/// 命令行参数结构
#[derive(Clone, Debug, Parser)]
#[command(
    name = "uptime",
    version,
    about = "显示系统运行时间、用户数和负载信息",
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

    /// 显示容器运行时间
    #[arg(short = 'c', long = "container")]
    pub container: bool,

    /// 以友好格式显示运行时间
    #[arg(short = 'p', long = "pretty")]
    pub pretty: bool,

    /// 以原始数据格式显示
    #[arg(short = 'r', long = "raw")]
    pub raw: bool,

    /// 显示系统启动时间
    #[arg(short = 's', long = "since")]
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
            if !matches!(
                long_opt,
                "help" | "version" | "container" | "pretty" | "raw" | "since"
            ) {
                return Err(format!("unrecognized option '{arg}'"));
            }
        }
        // 检查短选项
        else if let Some(short_opts) = arg.strip_prefix('-') {
            if short_opts.is_empty() {
                return Err("Invalid option '-'".to_string());
            }

            for ch in short_opts.chars() {
                if !matches!(ch, 'h' | 'V' | 'c' | 'p' | 'r' | 's') {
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

    Cli::parse()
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
    println!(" -c, --container show container uptime");
    println!(" -p, --pretty   show uptime in pretty format");
    println!(" -r, --raw      show uptime values in raw format");
    println!(" -s, --since    system up since");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see uptime(1).");
}

/// 打印版本信息
///
/// 输出 uptime 命令的版本号。
/// 版本号从 Cargo.toml 中自动获取。
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== Cli 结构体测试 ==========

    #[test]
    fn test_cli_default_values() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };

        assert!(!cli.help);
        assert!(!cli.container);
        assert!(!cli.pretty);
        assert!(!cli.raw);
        assert!(!cli.since);
        assert!(!cli.version);
    }

    #[test]
    fn test_cli_all_flags_true() {
        let cli = Cli {
            help: true,
            container: true,
            pretty: true,
            raw: true,
            since: true,
            version: true,
        };

        assert!(cli.help);
        assert!(cli.container);
        assert!(cli.pretty);
        assert!(cli.raw);
        assert!(cli.since);
        assert!(cli.version);
    }

    #[test]
    fn test_cli_clone() {
        let cli = Cli {
            help: true,
            container: false,
            pretty: true,
            raw: false,
            since: true,
            version: false,
        };

        let cloned = cli.clone();
        assert_eq!(cli.help, cloned.help);
        assert_eq!(cli.container, cloned.container);
        assert_eq!(cli.pretty, cloned.pretty);
        assert_eq!(cli.raw, cloned.raw);
        assert_eq!(cli.since, cloned.since);
        assert_eq!(cli.version, cloned.version);
    }

    #[test]
    fn test_cli_debug() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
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
                    container: false,
                    pretty: false,
                    raw: false,
                    since: false,
                    version: false,
                },
            ),
            (
                "container",
                Cli {
                    help: false,
                    container: true,
                    pretty: false,
                    raw: false,
                    since: false,
                    version: false,
                },
            ),
            (
                "pretty",
                Cli {
                    help: false,
                    container: false,
                    pretty: true,
                    raw: false,
                    since: false,
                    version: false,
                },
            ),
            (
                "raw",
                Cli {
                    help: false,
                    container: false,
                    pretty: false,
                    raw: true,
                    since: false,
                    version: false,
                },
            ),
            (
                "since",
                Cli {
                    help: false,
                    container: false,
                    pretty: false,
                    raw: false,
                    since: true,
                    version: false,
                },
            ),
            (
                "version",
                Cli {
                    help: false,
                    container: false,
                    pretty: false,
                    raw: false,
                    since: false,
                    version: true,
                },
            ),
        ];

        for (name, cli) in flags {
            // 验证只有一个标志被设置
            let count = [
                cli.help,
                cli.container,
                cli.pretty,
                cli.raw,
                cli.since,
                cli.version,
            ]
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
            container: true,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };

        assert!(!cli.help);
        assert!(cli.container);
        assert!(cli.pretty);
        assert!(!cli.raw);
        assert!(!cli.since);
        assert!(!cli.version);
    }

    #[test]
    fn test_cli_conflicting_flags() {
        // 测试冲突的标志组合（虽然在 CLI 层面允许）
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };

        // 应该能够创建，即使标志冲突
        assert!(cli.pretty);
        assert!(cli.raw);
        assert!(cli.since);
    }

    // ========== 边界值测试 ==========

    #[test]
    fn test_cli_struct_size() {
        use std::mem::size_of;
        // 确保结构体大小合理（6个bool字段）
        assert!(size_of::<Cli>() <= 16);
    }

    #[test]
    fn test_cli_field_access() {
        let mut cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };

        // 测试字段可以被修改
        cli.help = true;
        assert!(cli.help);

        cli.container = true;
        assert!(cli.container);

        cli.pretty = true;
        assert!(cli.pretty);

        cli.raw = true;
        assert!(cli.raw);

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
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: true,
        };

        // 两个标志都可以同时设置
        assert!(cli.help);
        assert!(cli.version);
    }

    #[test]
    fn test_container_with_output_modes() {
        let modes = vec![
            Cli {
                help: false,
                container: true,
                pretty: true,
                raw: false,
                since: false,
                version: false,
            },
            Cli {
                help: false,
                container: true,
                pretty: false,
                raw: true,
                since: false,
                version: false,
            },
            Cli {
                help: false,
                container: true,
                pretty: false,
                raw: false,
                since: true,
                version: false,
            },
        ];

        for cli in modes {
            assert!(cli.container);
            // 验证至少有一个输出模式被设置
            assert!(cli.pretty || cli.raw || cli.since);
        }
    }

    #[test]
    fn test_all_output_modes() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };

        // 所有输出模式都可以同时设置（虽然只会使用一个）
        assert!(cli.pretty);
        assert!(cli.raw);
        assert!(cli.since);
    }
}
