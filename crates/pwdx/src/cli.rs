//! pwdx 命令行参数解析
//!
//! 手动解析参数以完全对齐原生 pwdx 的行为，包括错误消息格式

use crate::types::{Config, OutputFormat, SortBy, WatchConfig};

/// 解析命令行参数
///
/// 完全对齐原生 pwdx 的参数解析行为：
/// - 支持 -h/--help 和 -V/--version
/// - 验证 PID 必须是正整数
/// - 支持扩展选项（JSON、表格、监控等）
pub fn parse() -> Result<Config, String> {
    let mut config = Config::default();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        if arg.is_empty() {
            continue;
        }

        if arg.starts_with("--") {
            // 长选项
            match arg.as_str() {
                "--help" => {
                    config.help = true;
                    return Ok(config);
                }
                "--version" => {
                    config.version = true;
                    return Ok(config);
                }
                "--json" => {
                    config.output_format = OutputFormat::Json;
                }
                "--table" => {
                    config.output_format = OutputFormat::Table;
                }
                "--path-only" => {
                    config.output_format = OutputFormat::PathOnly;
                }
                "--watch" => {
                    config.watch_mode = Some(WatchConfig::default());
                }
                "--quiet" => {
                    config.quiet = true;
                }
                "--only-existing" => {
                    config.filter_options.only_existing = true;
                }
                "--only-accessible" => {
                    config.filter_options.only_accessible = true;
                }
                "--interval" => {
                    let interval = parse_next_arg(&mut args, "--interval")?;
                    config
                        .watch_mode
                        .get_or_insert_with(WatchConfig::default)
                        .interval = interval;
                }
                "--count" => {
                    let count = parse_next_arg(&mut args, "--count")?;
                    config
                        .watch_mode
                        .get_or_insert_with(WatchConfig::default)
                        .max_iterations = Some(count);
                }
                "--clear" => {
                    config
                        .watch_mode
                        .get_or_insert_with(WatchConfig::default)
                        .clear_screen = true;
                }
                "--filter" => {
                    let prefix = args.next().ok_or_else(|| {
                        "pwdx: option '--filter' requires an argument".to_string()
                    })?;
                    config.filter_options.path_prefix = Some(prefix);
                }
                "--sort" => {
                    let sort_str = args
                        .next()
                        .ok_or_else(|| "pwdx: option '--sort' requires an argument".to_string())?;
                    config.filter_options.sort_by = SortBy::from_str(&sort_str)?;
                }
                _ => {
                    return Err(format!("pwdx: unrecognized option '{arg}'"));
                }
            }
        } else if arg.starts_with('-') && arg.len() > 1 {
            // 短选项
            let chars: Vec<char> = arg.chars().skip(1).collect();
            for ch in chars {
                match ch {
                    'h' => {
                        config.help = true;
                        return Ok(config);
                    }
                    'V' => {
                        config.version = true;
                        return Ok(config);
                    }
                    'q' => {
                        config.quiet = true;
                    }
                    'j' => {
                        config.output_format = OutputFormat::Json;
                    }
                    't' => {
                        config.output_format = OutputFormat::Table;
                    }
                    'p' => {
                        config.output_format = OutputFormat::PathOnly;
                    }
                    'w' => {
                        config.watch_mode = Some(WatchConfig::default());
                    }
                    'i' => {
                        let interval = parse_next_arg(&mut args, "-i")?;
                        config
                            .watch_mode
                            .get_or_insert_with(WatchConfig::default)
                            .interval = interval;
                    }
                    'n' => {
                        let count = parse_next_arg(&mut args, "-n")?;
                        config
                            .watch_mode
                            .get_or_insert_with(WatchConfig::default)
                            .max_iterations = Some(count);
                    }
                    'c' => {
                        config
                            .watch_mode
                            .get_or_insert_with(WatchConfig::default)
                            .clear_screen = true;
                    }
                    'f' => {
                        let prefix = args
                            .next()
                            .ok_or_else(|| "pwdx: option '-f' requires an argument".to_string())?;
                        config.filter_options.path_prefix = Some(prefix);
                    }
                    's' => {
                        let sort_str = args
                            .next()
                            .ok_or_else(|| "pwdx: option '-s' requires an argument".to_string())?;
                        config.filter_options.sort_by = SortBy::from_str(&sort_str)?;
                    }
                    _ => {
                        return Err(format!("pwdx: invalid option -- '{ch}'"));
                    }
                }
            }
        } else {
            // PID 参数
            match arg.parse::<i32>() {
                Ok(pid) => {
                    if pid <= 0 {
                        return Err(format!("pwdx: invalid process id: {arg}"));
                    }
                    config.pids.push(pid);
                }
                Err(_) => {
                    return Err(format!("pwdx: invalid process id: {arg}"));
                }
            }
        }
    }

    // 验证配置
    validate(&config)?;

    Ok(config)
}

/// 解析下一个参数为数值
fn parse_next_arg<T: std::str::FromStr, I: Iterator<Item = String>>(
    args: &mut I,
    option: &str,
) -> Result<T, String> {
    let value_str = args
        .next()
        .ok_or_else(|| format!("pwdx: option '{option}' requires an argument"))?;

    value_str
        .parse::<T>()
        .map_err(|_| format!("pwdx: invalid argument for '{option}': {value_str}"))
}

/// 验证配置
fn validate(config: &Config) -> Result<(), String> {
    // 如果不是帮助或版本，必须提供 PID
    if !config.help && !config.version && config.pids.is_empty() {
        return Err("pwdx: no process id specified".to_string());
    }

    // JSON 格式不支持监控模式（因为需要持续输出有效的 JSON）
    if config.watch_mode.is_some() && config.output_format == OutputFormat::Json {
        return Err("pwdx: watch mode not supported with JSON output".to_string());
    }

    Ok(())
}

/// 打印帮助信息到标准输出
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" pwdx [options] pid...");
    println!();
    println!("Options:");
    println!(" -h, --help              display this help and exit");
    println!(" -V, --version           output version information and exit");
    println!(" -q, --quiet             quiet mode, no output");
    println!();
    println!("Output formats:");
    println!(" -j, --json              JSON format output");
    println!(" -t, --table             table format output");
    println!(" -p, --path-only         output paths only");
    println!();
    println!("Watch mode:");
    println!(" -w, --watch             continuous monitoring");
    println!(" -i, --interval <secs>   refresh interval (default: 1)");
    println!(" -n, --count <num>       number of iterations");
    println!(" -c, --clear             clear screen on each update");
    println!();
    println!("Filtering:");
    println!(" -f, --filter <prefix>   filter by path prefix");
    println!(" -s, --sort <type>       sort by: pid, path, none");
    println!("     --only-existing     show only existing processes");
    println!("     --only-accessible   show only accessible processes");
    println!();
    println!("For more details see pwdx(1).");
}

/// 打印版本信息
pub fn print_version() {
    println!("pwdx from procps-ng 4.0.5 (Rust rewrite)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_pid() {
        // 模拟命令行参数
        std::env::set_var("TEST_ARGS", "1234");
        // 注意：实际测试中需要模拟 std::env::args()
        // 这里只是示例结构
    }

    #[test]
    fn test_validate_no_pids() {
        let config = Config::default();
        assert!(validate(&config).is_err());
    }

    #[test]
    fn test_validate_with_help() {
        let config = Config {
            help: true,
            ..Default::default()
        };
        assert!(validate(&config).is_ok());
    }

    #[test]
    fn test_validate_watch_with_json() {
        let config = Config {
            pids: vec![1234],
            watch_mode: Some(WatchConfig::default()),
            output_format: OutputFormat::Json,
            ..Default::default()
        };
        assert!(validate(&config).is_err());
    }

    #[test]
    fn test_sort_by_from_str() {
        assert!(matches!(SortBy::from_str("pid"), Ok(SortBy::Pid)));
        assert!(matches!(SortBy::from_str("path"), Ok(SortBy::Path)));
        assert!(matches!(SortBy::from_str("none"), Ok(SortBy::None)));
        assert!(SortBy::from_str("invalid").is_err());
    }
}
