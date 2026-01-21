//! 命令行参数解析
//!
//! 使用 clap derive 定义 snice 命令的命令行参数解析。
//!
//! # 支持的选项
//!
//! - `-n <VALUE>`: 指定 nice 值（默认 4）
//! - `-u, --user <USER>`: 按用户选择进程
//! - `-t, --tty <TTY>`: 按终端选择进程
//! - `-c, --command <COMMAND>`: 按命令选择进程
//! - `-p, --pid <PID>`: 按 PID 选择进程
//! - `-v, --verbose`: 详细输出模式
//! - `-i, --interactive`: 交互确认模式
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # Nice 值格式
//!
//! 支持多种 nice 值指定格式：
//! - 正数: `4`, `10`（降低优先级）
//! - 负数: `-5`, `-10`（提高优先级，需要权限）
//! - 带符号: `+4`, `-5`
//! - 传统格式: `+4` 作为第一个位置参数
//!
//! # 示例
//!
//! ```bash
//! # 将用户 root 的所有进程 nice 值设为 10
//! snice -n 10 -u root
//!
//! # 使用默认 nice 值（4）
//! snice -u root
//!
//! # 传统语法
//! snice +10 root
//! ```

use clap::Parser;

use crate::config::Config;
use crate::error::SniceError;
use crate::types::NICE_DEFAULT;

/// snice - 按条件调整进程优先级
///
/// 根据用户、终端、命令或 PID 选择进程并调整其 nice 值。
/// nice 值范围为 -20（最高优先级）到 19（最低优先级）。
/// 默认 nice 值为 4。
#[derive(Parser, Debug)]
#[command(
    name = "snice",
    version,
    disable_help_flag = true,
    about = "Renice processes selected by user, terminal, command, or pid",
    after_help = "The default priority is +4. (snice +4 ...)\n\
                  Priority numbers range from +20 (slowest) to -20 (fastest).\n\
                  Negative priority numbers are restricted to administrative users.\n\n\
                  For more details see snice(1)."
)]
pub struct Cli {
    /// Nice value (priority adjustment)
    ///
    /// 指定要设置的 nice 值。正值降低优先级，负值提高优先级（需要权限）。
    /// 范围：-20（最高优先级）到 19（最低优先级）。
    /// 注意：-n 选项在原生 snice 中表示 --no-action（不实际执行），
    /// 但为了兼容性，我们将其用作 nice 值的短选项（无长选项）。
    #[arg(
        short = 'n',
        value_name = "VALUE",
        allow_hyphen_values = true
    )]
    pub nice: Option<i32>,

    /// Select processes by user
    ///
    /// 按用户名选择进程。可以多次指定以选择多个用户的进程。
    #[arg(short = 'u', long = "user", value_name = "USER")]
    pub user: Vec<String>,

    /// Select processes by terminal
    ///
    /// 按终端选择进程。支持多种格式：pts/0、0、/dev/pts/0。
    #[arg(short = 't', long = "tty", value_name = "TTY")]
    pub tty: Vec<String>,

    /// Select processes by command name
    ///
    /// 按命令名选择进程。匹配进程的命令名（comm）。
    #[arg(short = 'c', long = "command", value_name = "COMMAND")]
    pub command: Vec<String>,

    /// Select processes by PID
    ///
    /// 按进程 ID 选择进程。
    #[arg(short = 'p', long = "pid", value_name = "PID")]
    pub pid: Vec<i32>,

    /// Explain what is being done
    ///
    /// 启用详细输出模式，显示每个被调整优先级的进程的详细信息。
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,

    /// Interactive mode - confirm before renicing
    ///
    /// 启用交互模式，在调整每个进程优先级前询问用户确认。
    #[arg(short = 'i', long = "interactive")]
    pub interactive: bool,

    /// Print help information
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// Positional arguments (nice value and/or users in legacy syntax)
    ///
    /// 位置参数，用于支持传统语法。
    /// 第一个以 +/- 开头的数字被视为 nice 值，其余被视为用户名或 PID。
    #[arg(value_name = "EXPRESSION")]
    pub args: Vec<String>,
}

/// 打印自定义帮助信息到 stderr
fn print_help() {
    use std::io::Write;
    let mut stderr = std::io::stderr();
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "Usage:");
    let _ = writeln!(stderr, " snice [new priority] [options] <expression>");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "Options:");
    let _ = writeln!(stderr, " -f, --fast         fast mode (not implemented)");
    let _ = writeln!(stderr, " -i, --interactive  interactive");
    let _ = writeln!(stderr, " -l, --list         list all signal names");
    let _ = writeln!(stderr, " -L, --table        list all signal names in a nice table");
    let _ = writeln!(stderr, " -n, --no-action    do not actually kill processes; just print what would happen");
    let _ = writeln!(stderr, " -v, --verbose      explain what is being done");
    let _ = writeln!(stderr, " -w, --warnings     enable warnings (not implemented)");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "Expression can be: terminal, user, pid, command.");
    let _ = writeln!(stderr, "The options below may be used to ensure correct interpretation.");
    let _ = writeln!(stderr, " -c, --command <command>  expression is a command name");
    let _ = writeln!(stderr, " -p, --pid <pid>          expression is a process id number");
    let _ = writeln!(stderr, " -t, --tty <tty>          expression is a terminal");
    let _ = writeln!(stderr, " -u, --user <username>    expression is a username");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "Alternatively, expression can be:");
    let _ = writeln!(stderr, " --ns <pid>               match the processes that belong to the same");
    let _ = writeln!(stderr, "                          namespace as <pid>");
    let _ = writeln!(stderr, " --nslist <ns,...>        list which namespaces will be considered for");
    let _ = writeln!(stderr, "                          the --ns option; available namespaces are");
    let _ = writeln!(stderr, ":                          ipc, mnt, net, pid, user, uts");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, " -h, --help     display this help and exit");
    let _ = writeln!(stderr, " -V, --version  output version information and exit");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "The default priority is +4. (snice +4 ...)");
    let _ = writeln!(stderr, "Priority numbers range from +20 (slowest) to -20 (fastest).");
    let _ = writeln!(stderr, "Negative priority numbers are restricted to administrative users.");
    let _ = writeln!(stderr);
    let _ = writeln!(stderr, "For more details see snice(1).");
    let _ = stderr.flush();
}

/// 预处理命令行参数，将传统 nice 值格式转换为标准格式
///
/// 例如：`+10` -> `-n=10`，`-5` -> `-n=-5`
///
/// 传统语法中，第一个以 +/- 开头且后跟数字的参数被视为 nice 值。
/// 注意：负数 nice 值使用 `-n=-5` 格式，避免被 clap 误解析为选项。
///
/// 只有在以下情况下才将参数视为传统 nice 值：
/// 1. 参数以 + 开头（如 +10）
/// 2. 参数以 - 开头且前一个参数不是需要值的选项（如 -n, -u 等）
fn preprocess_args(args: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    let mut nice_found = false;
    let mut prev_needs_value = false;

    // 需要值的选项
    let options_with_value = [
        "-n",
        "-u",
        "--user",
        "-t",
        "--tty",
        "-c",
        "--command",
        "-p",
        "--pid",
    ];

    for (i, arg) in args.iter().enumerate() {
        // 跳过程序名
        if i == 0 {
            result.push(arg.clone());
            continue;
        }

        // 如果前一个参数是需要值的选项，当前参数是该选项的值，不做转换
        if prev_needs_value {
            result.push(arg.clone());
            prev_needs_value = false;
            continue;
        }

        // 检查当前参数是否是需要值的选项
        if options_with_value.contains(&arg.as_str()) {
            result.push(arg.clone());
            prev_needs_value = true;
            continue;
        }

        // 如果还没找到 nice 值，检查是否是传统 nice 值格式
        // 只有以 + 开头的才无条件转换，以 - 开头的需要确保不是选项
        if !nice_found && is_nice_format(arg) {
            // 去掉前导 + 号（如果有）
            let value = if let Some(stripped) = arg.strip_prefix('+') {
                stripped.to_string()
            } else {
                // 负数需要原样保留
                arg.clone()
            };
            // 使用 -n=<value> 格式，避免负数被误解析为选项
            result.push(format!("-n={}", value));
            nice_found = true;
            continue;
        }

        result.push(arg.clone());
    }

    result
}

/// 检查字符串是否是传统 nice 值格式
///
/// 传统格式：+N 或 -N（其中 N 是数字）
/// 注意：不能与其他选项冲突（如 -u, -t 等）
fn is_nice_format(s: &str) -> bool {
    // 必须以 + 或 - 开头
    if !s.starts_with('+') && !s.starts_with('-') {
        return false;
    }

    // 获取符号后的部分
    let rest = &s[1..];

    // 必须是纯数字
    if rest.is_empty() {
        return false;
    }

    // 检查是否是纯数字
    rest.chars().all(|c| c.is_ascii_digit())
}

/// 规范化终端名称
///
/// 将终端名称转换为标准格式（如 "0" -> "pts/0"）
fn normalize_tty(tty: &str) -> String {
    let tty = tty.trim();

    // 如果已经是完整路径，去掉 /dev/ 前缀
    if let Some(stripped) = tty.strip_prefix("/dev/") {
        return stripped.to_string();
    }

    // 如果是纯数字，假设是 pts/N
    if tty.chars().all(|c| c.is_ascii_digit()) {
        return format!("pts/{}", tty);
    }

    // 其他情况，原样返回
    tty.to_string()
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
///
/// # 返回值
///
/// * `Ok(Config)` - 成功解析配置
/// * `Err(SniceError)` - 解析失败（如无效的 nice 值）
///
/// # 示例
///
/// ```no_run
/// use snice::cli;
///
/// let config = cli::parse().unwrap();
/// println!("Nice value: {}", config.nice_value);
/// ```
pub fn parse() -> Result<Config, SniceError> {
    let args: Vec<String> = std::env::args().collect();
    parse_from(args)
}

/// 从给定参数解析配置
///
/// 用于测试和程序化调用。
///
/// # 参数
///
/// * `args` - 命令行参数列表（第一个元素应为程序名）
///
/// # 返回值
///
/// * `Ok(Config)` - 成功解析配置
/// * `Err(SniceError)` - 解析失败
pub fn parse_from(args: Vec<String>) -> Result<Config, SniceError> {
    // 预处理参数，转换传统 nice 值格式
    let processed_args = preprocess_args(args);

    // 使用 clap 解析，捕获错误以自定义错误处理
    let cli = match Cli::try_parse_from(processed_args) {
        Ok(cli) => cli,
        Err(e) => {
            // 提取错误信息并格式化为原生风格
            let error_msg = e.to_string();
            // 查找 "unexpected argument" 或其他错误类型
            if error_msg.contains("unexpected argument") {
                // 提取选项名称
                if let Some(start) = error_msg.find('\'') {
                    if let Some(end) = error_msg[start + 1..].find('\'') {
                        let option = &error_msg[start + 1..start + 1 + end];
                        eprintln!("/usr/bin/snice: unrecognized option '{}'", option);
                    } else {
                        eprintln!("/usr/bin/snice: {}", error_msg.lines().next().unwrap_or(&error_msg));
                    }
                } else {
                    eprintln!("/usr/bin/snice: {}", error_msg.lines().next().unwrap_or(&error_msg));
                }
            } else {
                eprintln!("/usr/bin/snice: {}", error_msg.lines().next().unwrap_or(&error_msg));
            }
            // 显示完整帮助信息
            print_help();
            // 使用退出码 1（与原生实现一致）
            std::process::exit(1);
        }
    };

    // 处理帮助标志
    if cli.help {
        print_help();
        std::process::exit(0);
    }

    // 收集选择条件
    let mut users = cli.user;
    let ttys: Vec<String> = cli.tty.iter().map(|t| normalize_tty(t)).collect();
    let commands = cli.command;
    let mut pids = cli.pid;

    // 处理位置参数（传统语法）
    // 如果没有通过选项指定条件，位置参数被视为用户名或 PID
    if users.is_empty() && ttys.is_empty() && commands.is_empty() && pids.is_empty() {
        for arg in &cli.args {
            if let Ok(pid) = arg.parse::<i32>() {
                pids.push(pid);
            } else {
                users.push(arg.clone());
            }
        }
    }

    // 获取 nice 值，使用默认值 4
    let nice_value = cli.nice.unwrap_or(NICE_DEFAULT);

    // 构建配置
    Config::from_cli(
        nice_value,
        users,
        ttys,
        commands,
        pids,
        cli.verbose,
        cli.interactive,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{NICE_DEFAULT, NICE_MAX, NICE_MIN};

    // === 预处理参数测试 ===

    #[test]
    fn test_preprocess_args_positive_nice() {
        let args = vec!["snice".to_string(), "+10".to_string(), "root".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec!["snice".to_string(), "-n=10".to_string(), "root".to_string()]
        );
    }

    #[test]
    fn test_preprocess_args_negative_nice() {
        let args = vec!["snice".to_string(), "-5".to_string(), "root".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec!["snice".to_string(), "-n=-5".to_string(), "root".to_string()]
        );
    }

    #[test]
    fn test_preprocess_args_no_nice() {
        let args = vec![
            "snice".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-v".to_string(),
        ];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "snice".to_string(),
                "-u".to_string(),
                "root".to_string(),
                "-v".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_short_option() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "10".to_string(),
        ];
        let result = preprocess_args(args);
        // 短选项不应被修改
        assert_eq!(
            result,
            vec![
                "snice".to_string(),
                "-n".to_string(),
                "10".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_only_first_nice() {
        // 只有第一个 nice 格式参数被转换
        let args = vec!["snice".to_string(), "+10".to_string(), "+5".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "snice".to_string(),
                "-n=10".to_string(),
                "+5".to_string() // 第二个不转换
            ]
        );
    }

    // === is_nice_format 测试 ===

    #[test]
    fn test_is_nice_format_positive() {
        assert!(is_nice_format("+10"));
        assert!(is_nice_format("+0"));
        assert!(is_nice_format("+19"));
    }

    #[test]
    fn test_is_nice_format_negative() {
        assert!(is_nice_format("-5"));
        assert!(is_nice_format("-20"));
        assert!(is_nice_format("-0"));
    }

    #[test]
    fn test_is_nice_format_invalid() {
        assert!(!is_nice_format("10")); // 无符号
        assert!(!is_nice_format("root")); // 非数字
        assert!(!is_nice_format("-u")); // 选项
        assert!(!is_nice_format("-")); // 只有符号
        assert!(!is_nice_format("+")); // 只有符号
        assert!(!is_nice_format("-abc")); // 非数字
        assert!(!is_nice_format("+abc")); // 非数字
    }

    // === normalize_tty 测试 ===

    #[test]
    fn test_normalize_tty_number() {
        assert_eq!(normalize_tty("0"), "pts/0");
        assert_eq!(normalize_tty("1"), "pts/1");
        assert_eq!(normalize_tty("10"), "pts/10");
    }

    #[test]
    fn test_normalize_tty_pts() {
        assert_eq!(normalize_tty("pts/0"), "pts/0");
        assert_eq!(normalize_tty("pts/1"), "pts/1");
    }

    #[test]
    fn test_normalize_tty_dev_path() {
        assert_eq!(normalize_tty("/dev/pts/0"), "pts/0");
        assert_eq!(normalize_tty("/dev/tty1"), "tty1");
    }

    #[test]
    fn test_normalize_tty_tty() {
        assert_eq!(normalize_tty("tty1"), "tty1");
        assert_eq!(normalize_tty("tty0"), "tty0");
    }

    // === parse_from 基本测试 ===

    #[test]
    fn test_parse_from_empty_args() {
        let args = vec!["snice".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, NICE_DEFAULT);
    }

    #[test]
    fn test_parse_from_default_nice() {
        let args = vec!["snice".to_string(), "-u".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, NICE_DEFAULT);
        assert_eq!(config.nice_value, 4);
    }

    #[test]
    fn test_parse_from_nice_option() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "10".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 10);
    }

    #[test]
    fn test_parse_from_nice_negative() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "-10".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, -10);
    }

    #[test]
    fn test_parse_from_nice_min() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "-20".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, NICE_MIN);
    }

    #[test]
    fn test_parse_from_nice_max() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "19".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, NICE_MAX);
    }

    // === 选项测试 ===

    #[test]
    fn test_parse_from_user_option() {
        let args = vec!["snice".to_string(), "-u".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
    }

    #[test]
    fn test_parse_from_tty_option() {
        let args = vec!["snice".to_string(), "-t".to_string(), "pts/0".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_from_command_option() {
        let args = vec!["snice".to_string(), "-c".to_string(), "bash".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
    }

    #[test]
    fn test_parse_from_pid_option() {
        let args = vec!["snice".to_string(), "-p".to_string(), "1234".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.pids, vec![1234]);
    }

    #[test]
    fn test_parse_from_verbose_option() {
        let args = vec![
            "snice".to_string(),
            "-v".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
    }

    #[test]
    fn test_parse_from_interactive_option() {
        let args = vec![
            "snice".to_string(),
            "-i".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.interactive);
    }

    // === 位置参数测试（传统语法）===

    #[test]
    fn test_parse_from_positional_user() {
        let args = vec!["snice".to_string(), "root".to_string(), "user1".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.users,
            vec!["root".to_string(), "user1".to_string()]
        );
    }

    #[test]
    fn test_parse_from_positional_with_nice() {
        let args = vec!["snice".to_string(), "+10".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 10);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
    }

    #[test]
    fn test_parse_from_positional_negative_nice() {
        let args = vec!["snice".to_string(), "-5".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, -5);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
    }

    // === 长选项测试 ===

    #[test]
    fn test_parse_from_long_options() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "10".to_string(),
            "--user".to_string(),
            "root".to_string(),
            "--verbose".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 10);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert!(config.verbose);
    }

    // === 多值选项测试 ===

    #[test]
    fn test_parse_from_multiple_users() {
        let args = vec![
            "snice".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-u".to_string(),
            "user1".to_string(),
            "-u".to_string(),
            "user2".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.users,
            vec!["root".to_string(), "user1".to_string(), "user2".to_string()]
        );
    }

    #[test]
    fn test_parse_from_multiple_ttys() {
        let args = vec![
            "snice".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
            "-t".to_string(),
            "pts/1".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.ttys,
            vec!["pts/0".to_string(), "pts/1".to_string()]
        );
    }

    #[test]
    fn test_parse_from_multiple_commands() {
        let args = vec![
            "snice".to_string(),
            "-c".to_string(),
            "bash".to_string(),
            "-c".to_string(),
            "vim".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.commands,
            vec!["bash".to_string(), "vim".to_string()]
        );
    }

    #[test]
    fn test_parse_from_multiple_pids() {
        let args = vec![
            "snice".to_string(),
            "-p".to_string(),
            "1234".to_string(),
            "-p".to_string(),
            "5678".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.pids, vec![1234, 5678]);
    }

    // === 组合选项测试 ===

    #[test]
    fn test_parse_from_mixed_options() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "10".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
            "-c".to_string(),
            "bash".to_string(),
            "-v".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 10);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
        assert!(config.verbose);
    }

    #[test]
    fn test_parse_from_all_options() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "15".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
            "-c".to_string(),
            "bash".to_string(),
            "-p".to_string(),
            "1234".to_string(),
            "-v".to_string(),
            "-i".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 15);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
        assert_eq!(config.criteria.pids, vec![1234]);
        assert!(config.verbose);
        assert!(config.interactive);
    }

    #[test]
    fn test_parse_from_tty_normalization() {
        let args = vec![
            "snice".to_string(),
            "-t".to_string(),
            "/dev/pts/0".to_string(),
            "-t".to_string(),
            "1".to_string(),
            "-t".to_string(),
            "tty1".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.ttys,
            vec!["pts/0".to_string(), "pts/1".to_string(), "tty1".to_string()]
        );
    }

    // === 超出范围的 nice 值测试（不在解析阶段验证）===

    #[test]
    fn test_parse_from_nice_below_min() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "-21".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        // 配置阶段不验证，应该成功解析
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, -21);
    }

    #[test]
    fn test_parse_from_nice_above_max() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "20".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        // 配置阶段不验证，应该成功解析
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 20);
    }

    // === 边界值测试 ===

    #[test]
    fn test_parse_from_nice_zero() {
        let args = vec![
            "snice".to_string(),
            "-n".to_string(),
            "0".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 0);
    }

    #[test]
    fn test_parse_from_traditional_positive_zero() {
        let args = vec!["snice".to_string(), "+0".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.nice_value, 0);
    }
}
