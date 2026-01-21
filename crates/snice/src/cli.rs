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
    /// Do not actually kill processes; just print what would happen
    ///
    /// 不实际执行操作，仅显示将要执行的操作（dry-run 模式）。
    #[arg(short = 'n', long = "no-action")]
    pub no_action: bool,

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

/// 打印自定义帮助信息
fn print_help_to<W: std::io::Write>(mut writer: W) {
    let _ = writeln!(writer);
    let _ = writeln!(writer, "Usage:");
    let _ = writeln!(writer, " snice [new priority] [options] <expression>");
    let _ = writeln!(writer);
    let _ = writeln!(writer, "Options:");
    let _ = writeln!(writer, " -f, --fast         fast mode (not implemented)");
    let _ = writeln!(writer, " -i, --interactive  interactive");
    let _ = writeln!(writer, " -l, --list         list all signal names");
    let _ = writeln!(
        writer,
        " -L, --table        list all signal names in a nice table"
    );
    let _ = writeln!(
        writer,
        " -n, --no-action    do not actually kill processes; just print what would happen"
    );
    let _ = writeln!(writer, " -v, --verbose      explain what is being done");
    let _ = writeln!(
        writer,
        " -w, --warnings     enable warnings (not implemented)"
    );
    let _ = writeln!(writer);
    let _ = writeln!(writer, "Expression can be: terminal, user, pid, command.");
    let _ = writeln!(
        writer,
        "The options below may be used to ensure correct interpretation."
    );
    let _ = writeln!(
        writer,
        " -c, --command <command>  expression is a command name"
    );
    let _ = writeln!(
        writer,
        " -p, --pid <pid>          expression is a process id number"
    );
    let _ = writeln!(writer, " -t, --tty <tty>          expression is a terminal");
    let _ = writeln!(writer, " -u, --user <username>    expression is a username");
    let _ = writeln!(writer);
    let _ = writeln!(writer, "Alternatively, expression can be:");
    let _ = writeln!(
        writer,
        " --ns <pid>               match the processes that belong to the same"
    );
    let _ = writeln!(writer, "                          namespace as <pid>");
    let _ = writeln!(
        writer,
        " --nslist <ns,...>        list which namespaces will be considered for"
    );
    let _ = writeln!(
        writer,
        "                          the --ns option; available namespaces are"
    );
    let _ = writeln!(
        writer,
        ":                          ipc, mnt, net, pid, user, uts"
    );
    let _ = writeln!(writer);
    let _ = writeln!(writer);
    let _ = writeln!(writer, " -h, --help     display this help and exit");
    let _ = writeln!(
        writer,
        " -V, --version  output version information and exit"
    );
    let _ = writeln!(writer);
    let _ = writeln!(writer, "The default priority is +4. (snice +4 ...)");
    let _ = writeln!(
        writer,
        "Priority numbers range from +20 (slowest) to -20 (fastest)."
    );
    let _ = writeln!(
        writer,
        "Negative priority numbers are restricted to administrative users."
    );
    let _ = writeln!(writer);
    let _ = writeln!(writer, "For more details see snice(1).");
    let _ = writer.flush();
}

/// 打印帮助信息到 stdout
fn print_help() {
    print_help_to(std::io::stdout());
}

/// 打印帮助信息到 stderr（用于错误情况）
fn print_help_stderr() {
    print_help_to(std::io::stderr());
}

/// 预处理命令行参数
///
/// 处理以 `-` 开头的数字（如 `-5`），避免被 clap 误解析为选项。
/// 将这些参数用 `--` 分隔符保护起来。
fn preprocess_args(args: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    let mut found_negative_nice = false;
    let mut prev_needs_value = false;

    // 需要值的选项
    let options_with_value = [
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

        // 如果前一个参数是需要值的选项，当前参数是该选项的值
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

        // 检查是否是负数 nice 值格式（如 -5, -10）
        // 必须在第一个位置参数位置，且不是已知选项
        if !found_negative_nice && is_nice_format(arg) && arg.starts_with('-') {
            // 在负数 nice 值前插入 -- 分隔符
            if result.len() == 1 || !result.contains(&"--".to_string()) {
                result.push("--".to_string());
            }
            result.push(arg.clone());
            found_negative_nice = true;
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

/// 检查用户是否存在
///
/// 通过尝试获取用户信息来验证用户名是否存在。
fn user_exists(username: &str) -> bool {
    use std::ffi::CString;

    // 尝试将用户名转换为 C 字符串
    let c_username = match CString::new(username) {
        Ok(s) => s,
        Err(_) => return false,
    };

    // 调用 getpwnam 检查用户是否存在
    unsafe {
        let pwd = libc::getpwnam(c_username.as_ptr());
        !pwd.is_null()
    }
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
                        eprintln!(
                            "/usr/bin/snice: {}",
                            error_msg.lines().next().unwrap_or(&error_msg)
                        );
                    }
                } else {
                    eprintln!(
                        "/usr/bin/snice: {}",
                        error_msg.lines().next().unwrap_or(&error_msg)
                    );
                }
            } else {
                eprintln!(
                    "/usr/bin/snice: {}",
                    error_msg.lines().next().unwrap_or(&error_msg)
                );
            }
            // 显示完整帮助信息到 stderr
            print_help_stderr();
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
    // 验证用户名是否存在
    let mut users = Vec::new();
    for user in &cli.user {
        // 尝试获取用户信息以验证用户是否存在
        if !user_exists(user) {
            // 原生 snice 在遇到不存在的用户时会静默退出（无输出）
            std::process::exit(0);
        }
        users.push(user.clone());
    }

    let ttys: Vec<String> = cli.tty.iter().map(|t| normalize_tty(t)).collect();
    let commands = cli.command;
    let mut pids = cli.pid;

    // 从位置参数中解析 nice 值和选择条件
    // 第一个以 +/- 开头的数字参数是 nice 值，其余是用户名或 PID
    let mut nice_value = None;
    let mut positional_args = Vec::new();

    for arg in &cli.args {
        // 如果还没找到 nice 值，检查是否是 nice 值格式
        if nice_value.is_none() && is_nice_format(arg) {
            // 去掉前导 + 号（如果有）
            let value_str = if let Some(stripped) = arg.strip_prefix('+') {
                stripped
            } else {
                arg.as_str()
            };
            // 尝试解析为整数
            if let Ok(value) = value_str.parse::<i32>() {
                nice_value = Some(value);
                continue;
            }
        }
        positional_args.push(arg.clone());
    }

    // 处理位置参数（传统语法）
    // 位置参数被视为用户名或 PID，无论是否已通过选项指定条件
    // 这与原生 snice 的行为一致
    for arg in &positional_args {
        if let Ok(pid) = arg.parse::<i32>() {
            pids.push(pid);
        } else {
            // 验证用户是否存在
            if !user_exists(arg) {
                // 原生 snice 在遇到不存在的用户时会静默退出（无输出）
                std::process::exit(0);
            }
            users.push(arg.clone());
        }
    }

    // 获取 nice 值，使用默认值 4
    let nice_value = nice_value.unwrap_or(NICE_DEFAULT);

    // 构建配置
    Config::from_cli(
        nice_value,
        users,
        ttys,
        commands,
        pids,
        cli.verbose,
        cli.interactive,
        cli.no_action,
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
        // 正数 nice 值不需要特殊处理
        assert_eq!(
            result,
            vec!["snice".to_string(), "+10".to_string(), "root".to_string()]
        );
    }

    #[test]
    fn test_preprocess_args_negative_nice() {
        let args = vec!["snice".to_string(), "-5".to_string(), "root".to_string()];
        let result = preprocess_args(args);
        // 负数 nice 值需要用 -- 分隔符保护
        assert_eq!(
            result,
            vec![
                "snice".to_string(),
                "--".to_string(),
                "-5".to_string(),
                "root".to_string()
            ]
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
        let args = vec!["snice".to_string(), "-n".to_string()];
        let result = preprocess_args(args);
        // -n 现在是 --no-action 标志
        assert_eq!(result, vec!["snice".to_string(), "-n".to_string(),]);
    }

    #[test]
    fn test_preprocess_args_only_first_nice() {
        // 只有第一个负数 nice 格式参数被保护
        let args = vec!["snice".to_string(), "+10".to_string(), "+5".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec!["snice".to_string(), "+10".to_string(), "+5".to_string()]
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
        // -n 现在是 --no-action 标志，使用位置参数指定 nice 值
        let args = vec![
            "snice".to_string(),
            "+10".to_string(),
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
            "+19".to_string(),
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
            "+10".to_string(),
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
            "+10".to_string(),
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
            "+15".to_string(),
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
            "+20".to_string(),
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
            "+0".to_string(),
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
