//! 命令行参数解析
//!
//! 使用 clap derive 定义 skill 命令的命令行参数解析。
//!
//! # 支持的选项
//!
//! - `-s, --signal <SIGNAL>`: 指定要发送的信号
//! - `-u, --user <USER>`: 按用户选择进程
//! - `-t, --tty <TTY>`: 按终端选择进程
//! - `-c, --command <COMMAND>`: 按命令选择进程
//! - `-p, --pid <PID>`: 按 PID 选择进程
//! - `-v, --verbose`: 详细输出模式
//! - `-i, --interactive`: 交互确认模式
//! - `-n, --no-action`: 不实际发送信号，仅显示将要执行的操作
//! - `-l, --list`: 列出所有信号名称
//! - `-L, --table`: 以表格格式列出信号
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 信号格式
//!
//! 支持多种信号指定格式：
//! - 数字: `9`, `15`
//! - 名称: `SIGTERM`, `TERM`, `SIGKILL`, `KILL`
//! - 短格式: `-9`, `-TERM`, `-KILL`（通过预处理转换为 `-s 9` 等）

use clap::Parser;

use crate::config::Config;
use crate::error::SkillError;
use crate::types::Signal;

/// 自定义帮助信息
const HELP_MESSAGE: &str = "\
Usage:
 skill [signal] [options] <expression>

Options:
 -f, --fast         fast mode (not implemented)
 -i, --interactive  interactive
 -l, --list         list all signal names
 -L, --table        list all signal names in a nice table
 -n, --no-action    do not actually kill processes; just print what would happen
 -v, --verbose      explain what is being done
 -w, --warnings     enable warnings (not implemented)

Expression can be: terminal, user, pid, command.
The options below may be used to ensure correct interpretation.
 -c, --command <command>  expression is a command name
 -p, --pid <pid>          expression is a process id number
 -t, --tty <tty>          expression is a terminal
 -u, --user <username>    expression is a username

Alternatively, expression can be:
 --ns <pid>               match the processes that belong to the same
                          namespace as <pid>
 --nslist <ns,...>        list which namespaces will be considered for
                          the --ns option; available namespaces are
:                          ipc, mnt, net, pid, user, uts


 -h, --help     display this help and exit
 -V, --version  output version information and exit

The default signal is TERM. Use -l or -L to list available signals.
Particularly useful signals include HUP, INT, KILL, STOP, CONT, and 0.
Alternate signals may be specified in three ways: -SIGKILL -KILL -9

For more details see skill(1).
";

/// skill - 按条件向进程发送信号
///
/// 根据用户、终端、命令或 PID 选择进程并发送信号。
#[derive(Parser, Debug)]
#[command(
    name = "skill",
    version,
    disable_help_flag = true,
    disable_version_flag = true,
    override_usage = "skill [signal] [options] <expression>",
    about = "",
    long_about = None,
    after_help = ""
)]
pub struct Cli {
    /// Signal to send (name or number) - internal use only, populated by preprocess_args
    #[arg(skip)]
    signal: Option<String>,

    /// Select processes by user
    #[arg(short = 'u', long = "user", value_name = "USER", hide = true)]
    pub user: Vec<String>,

    /// Select processes by terminal
    #[arg(short = 't', long = "tty", value_name = "TTY", hide = true)]
    pub tty: Vec<String>,

    /// Select processes by command name
    #[arg(short = 'c', long = "command", value_name = "COMMAND", hide = true)]
    pub command: Vec<String>,

    /// Select processes by PID
    #[arg(short = 'p', long = "pid", value_name = "PID", hide = true)]
    pub pid: Vec<i32>,

    /// Explain what is being done
    #[arg(short = 'v', long = "verbose", action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Interactive mode - confirm before sending signal
    #[arg(short = 'i', long = "interactive", hide = true)]
    pub interactive: bool,

    /// Do not actually send signals, just print what would happen
    #[arg(short = 'n', long = "no-action", hide = true)]
    pub no_action: bool,

    /// List all signal names
    #[arg(short = 'l', long = "list", hide = true)]
    pub list: bool,

    /// List all signal names in a nice table
    #[arg(short = 'L', long = "table", hide = true)]
    pub table: bool,

    /// Fast mode (not implemented)
    #[arg(short = 'f', long = "fast", hide = true)]
    pub fast: bool,

    /// Enable warnings (not implemented)
    #[arg(short = 'w', long = "warnings", hide = true)]
    pub warnings: bool,

    /// Display help and exit
    #[arg(short = 'h', long = "help", hide = true)]
    pub help: bool,

    /// Output version information and exit
    #[arg(short = 'V', long = "version", hide = true)]
    pub version_flag: bool,

    /// Positional arguments (users, terminals, commands, or PIDs in legacy syntax)
    #[arg(value_name = "EXPRESSION", hide = true)]
    pub args: Vec<String>,
}

/// 预处理命令行参数，提取传统信号格式并返回处理后的参数和信号
///
/// 例如：`-9` -> 提取信号 "9"，`-TERM` -> 提取信号 "TERM"
///
/// 返回 (处理后的参数, 提取的信号, 缺少参数的选项)
fn preprocess_args(args: Vec<String>) -> (Vec<String>, Option<String>, Option<String>) {
    let mut result = Vec::new();
    let mut signal = None;
    let mut missing_arg_opt = None;
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        if arg.starts_with('-') && arg.len() > 1 && !arg.starts_with("--") {
            let rest = &arg[1..];

            // 检查是否是已知的需要参数的选项
            if matches!(rest, "u" | "t" | "c" | "p") {
                // 这些选项需要参数
                result.push(arg.clone());
                i += 1;
                if i < args.len() {
                    let next_arg = &args[i];
                    // 检查下一个参数是否以 - 开头（可能是另一个选项）
                    if next_arg.starts_with('-') {
                        // 下一个参数看起来像一个选项，报告缺少参数
                        missing_arg_opt = Some(rest.to_string());
                        // 不要继续处理，让调用者处理错误
                        break;
                    }
                    // 下一个参数作为选项的值
                    result.push(args[i].clone());
                } else {
                    // 没有下一个参数，报告缺少参数
                    missing_arg_opt = Some(rest.to_string());
                    break;
                }
                i += 1;
                continue;
            }

            // 检查是否是不需要参数的选项
            if matches!(rest, "v" | "i" | "n" | "l" | "L" | "f" | "w" | "h" | "V") {
                // 这些选项不需要参数
                result.push(arg.clone());
                i += 1;
                continue;
            }

            // 检查是否是传统信号格式
            if is_signal_format(rest) {
                // 提取信号，只保留第一个信号
                if signal.is_none() {
                    signal = Some(rest.to_string());
                }
                i += 1;
                continue;
            }

            // 如果不是已知选项也不是信号格式，保留原样
            // 这样 clap 可以正确报告错误
            result.push(arg.clone());
            i += 1;
            continue;
        }
        result.push(arg.clone());
        i += 1;
    }

    (result, signal, missing_arg_opt)
}

/// 从 clap 错误信息中提取选项名称和类型
fn extract_option_from_error(err_msg: &str) -> Option<(String, bool)> {
    // 尝试匹配 "unexpected argument '...'" 格式
    if let Some(start) = err_msg.find('\'') {
        if let Some(end) = err_msg[start + 1..].find('\'') {
            let opt = &err_msg[start + 1..start + 1 + end];
            // 处理 "-- -s" 这种格式（clap 的错误信息）
            if opt.starts_with("-- -") {
                let actual_opt = &opt[3..]; // 跳过 "-- "
                if actual_opt.len() == 2
                    && actual_opt.starts_with('-')
                    && !actual_opt.starts_with("--")
                {
                    return Some((actual_opt[1..].to_string(), false));
                }
            }
            // 处理 "--option" 格式
            if opt.starts_with("--") {
                return Some((opt.to_string(), true));
            }
            // 处理 "-o" 格式
            if opt.starts_with('-') && opt.len() == 2 {
                return Some((opt[1..].to_string(), false));
            }
        }
    }
    None
}

/// 从 clap 错误信息中提取无效的参数值
fn extract_invalid_value(err_msg: &str) -> Option<String> {
    // 尝试匹配 "invalid value 'xxx'" 格式
    if let Some(start) = err_msg.find("invalid value '") {
        let start = start + "invalid value '".len();
        if let Some(end) = err_msg[start..].find('\'') {
            return Some(err_msg[start..start + end].to_string());
        }
    }
    None
}

/// 检查字符串是否是信号格式（数字或信号名称）
fn is_signal_format(s: &str) -> bool {
    // 纯数字（1-31）
    if let Ok(num) = s.parse::<i32>() {
        return (1..=31).contains(&num);
    }

    // 信号名称（如 TERM, KILL, SIGTERM, SIGKILL）
    Signal::from_name(s).is_some()
}

/// 规范化终端名称
///
/// 将终端名称转换为标准格式。
/// 注意：原生 skill 不接受 /dev/ 前缀和纯数字格式，
/// 这些格式会被视为无效并导致 "no process selection criteria" 错误。
/// 返回 None 表示无效的终端格式。
fn normalize_tty(tty: &str) -> Option<String> {
    let tty = tty.trim();

    // 原生 skill 不接受 /dev/ 前缀的路径
    if tty.starts_with("/dev/") {
        return None;
    }

    // 原生 skill 不接受纯数字格式
    if tty.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    // 验证 TTY 名称格式是否有效
    // 有效的 TTY 名称应该是：
    // - pts/N (伪终端)
    // - tty[0-9]+ (虚拟控制台)
    // - ttyS[0-9]+ (串口)
    // - console (控制台)
    // 其他格式被视为无效
    if let Some(num_part) = tty.strip_prefix("pts/") {
        // pts/N 格式，N 应该是数字
        if num_part.is_empty() || !num_part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    } else if let Some(suffix) = tty.strip_prefix("tty") {
        // tty 开头的格式
        if suffix.is_empty() {
            return None;
        }
        // ttyS[0-9]+ 或 tty[0-9]+
        if let Some(num_part) = suffix.strip_prefix('S') {
            if num_part.is_empty() || !num_part.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
        } else if !suffix.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    } else if tty == "console" {
        // console 是有效的
    } else {
        // 其他格式都视为无效
        return None;
    }

    // 通过验证，返回原样
    Some(tty.to_string())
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

/// 打印版本信息
pub fn print_version() {
    println!("skill from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

/// 打印帮助信息
pub fn print_help() {
    println!();
    print!("{}", HELP_MESSAGE);
}

/// 打印错误并显示帮助信息
pub fn print_error_and_help(err: &str) {
    eprintln!("{}: {}", env!("CARGO_PKG_NAME"), err);
    eprintln!();
    eprint!("{}", HELP_MESSAGE);
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
pub fn parse() -> Result<Config, SkillError> {
    let args: Vec<String> = std::env::args().collect();
    parse_from(args)
}

/// 从给定参数解析配置
pub fn parse_from(args: Vec<String>) -> Result<Config, SkillError> {
    // 获取程序名称（用于错误信息）
    let program_name = args.first().cloned().unwrap_or_else(|| "skill".to_string());

    // 预处理参数，提取传统信号格式
    let (processed_args, extracted_signal, missing_arg_opt) = preprocess_args(args);

    // 检查是否有选项缺少参数
    if let Some(opt) = missing_arg_opt {
        eprintln!("{}: option requires an argument -- '{}'", program_name, opt);
        eprintln!();
        eprint!("{}", HELP_MESSAGE);
        eprintln!();
        std::process::exit(1);
    }

    // 使用 clap 解析，捕获错误以自定义错误信息
    let mut cli = match Cli::try_parse_from(processed_args) {
        Ok(cli) => cli,
        Err(e) => {
            // 检查是否是缺少参数的错误
            let err_msg = e.to_string();
            if err_msg.contains("requires a value") || err_msg.contains("wasn't provided") {
                // 提取需要参数的选项名称
                // clap 的错误信息格式类似: "error: a value is required for '--pid <PID>' but none was supplied"
                // 或 "error: the following required arguments were not provided: ..."
                if let Some(opt_start) = err_msg.find("'--") {
                    if let Some(opt_end) = err_msg[opt_start + 1..].find('\'') {
                        let opt = &err_msg[opt_start + 1..opt_start + 1 + opt_end];
                        // 提取长选项的短形式
                        if opt.starts_with("--") {
                            let opt_name = opt
                                .trim_start_matches("--")
                                .split_whitespace()
                                .next()
                                .unwrap_or("");
                            // 映射长选项到短选项
                            let short_opt = match opt_name {
                                "pid" => "p",
                                "user" => "u",
                                "tty" => "t",
                                "command" => "c",
                                _ => opt_name,
                            };
                            eprintln!(
                                "{}: option requires an argument -- '{}'",
                                program_name, short_opt
                            );
                            eprintln!();
                            eprint!("{}", HELP_MESSAGE);
                            eprintln!();
                            std::process::exit(1);
                        }
                    }
                } else if let Some(opt_start) = err_msg.find("'-") {
                    if let Some(opt_end) = err_msg[opt_start + 1..].find('\'') {
                        let opt = &err_msg[opt_start + 1..opt_start + 1 + opt_end];
                        if opt.starts_with('-') && opt.len() == 2 {
                            eprintln!(
                                "{}: option requires an argument -- '{}'",
                                program_name,
                                &opt[1..]
                            );
                            eprintln!();
                            eprint!("{}", HELP_MESSAGE);
                            eprintln!();
                            std::process::exit(1);
                        }
                    }
                }
            }
            // 检查是否是无法识别的选项错误
            if err_msg.contains("unexpected argument") || err_msg.contains("unrecognized") {
                // 提取选项名称和类型
                if let Some((opt, is_long)) = extract_option_from_error(&err_msg) {
                    if is_long {
                        eprintln!("{}: unrecognized option '{}'", program_name, opt);
                    } else {
                        eprintln!("{}: invalid option -- '{}'", program_name, opt);
                    }
                    eprintln!();
                    eprint!("{}", HELP_MESSAGE);
                    eprintln!();
                    std::process::exit(1);
                }
            }
            // 检查是否是参数解析错误（如无效的数字格式）
            if err_msg.contains("invalid value") || err_msg.contains("invalid digit") {
                // 提取无效的参数值
                if let Some(invalid_arg) = extract_invalid_value(&err_msg) {
                    eprintln!("skill: failed to parse argument: '{}'", invalid_arg);
                    std::process::exit(1);
                }
            }
            // 检查是否是帮助或版本选项
            if e.kind() == clap::error::ErrorKind::DisplayHelp {
                print_help();
                std::process::exit(0);
            }
            if e.kind() == clap::error::ErrorKind::DisplayVersion {
                print_version();
                std::process::exit(0);
            }

            // 其他错误，使用默认处理
            e.exit();
        }
    };

    // 设置从传统格式提取的信号
    if let Some(sig) = extracted_signal {
        cli.signal = Some(sig);
    }

    // 处理帮助信息
    if cli.help {
        print_help();
        std::process::exit(0);
    }

    // 处理版本信息
    if cli.version_flag {
        print_version();
        std::process::exit(0);
    }

    // 处理列出信号的请求
    if cli.list {
        print_signal_list();
        std::process::exit(0);
    }
    if cli.table {
        print_signal_table();
        std::process::exit(0);
    }

    // 收集选择条件
    // 验证用户名是否存在
    let mut users = Vec::new();
    for user in &cli.user {
        // 尝试获取用户信息以验证用户是否存在
        if !user_exists(user) {
            // 原生 skill 在遇到不存在的用户时会报错
            eprintln!("skill: no process selection criteria");
            std::process::exit(1);
        }
        users.push(user.clone());
    }

    // 规范化终端名称，如果有无效格式则报错
    let mut ttys = Vec::new();
    for tty in &cli.tty {
        match normalize_tty(tty) {
            Some(normalized) => ttys.push(normalized),
            None => {
                // 原生 skill 在遇到无效终端格式时会报错
                eprintln!("skill: no process selection criteria");
                std::process::exit(1);
            }
        }
    }

    let mut commands = cli.command;
    let mut pids = cli.pid;

    // 检测是否使用了选项（而不是位置参数）
    // 必须在处理位置参数之前检查，以区分选项模式和位置参数模式
    let used_options =
        !users.is_empty() || !ttys.is_empty() || !commands.is_empty() || !pids.is_empty();

    // 处理位置参数（传统语法）
    // 位置参数被视为命令名称或 PID
    for arg in &cli.args {
        if let Ok(pid) = arg.parse::<i32>() {
            pids.push(pid);
        } else {
            // 原生 skill 将非数字位置参数视为命令名称
            commands.push(arg.clone());
        }
    }

    // 构建配置
    Config::from_cli(
        cli.signal.as_deref(),
        users,
        ttys,
        commands,
        pids,
        cli.verbose > 0,
        cli.interactive,
        cli.no_action,
        used_options,
    )
}

/// 打印信号列表（每行16个信号名称，与原生 skill 兼容）
fn print_signal_list() {
    let signals = [
        "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "BUS", "FPE", "KILL", "USR1", "SEGV", "USR2",
        "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CONT", "STOP", "TSTP", "TTIN", "TTOU", "URG",
        "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH", "POLL", "PWR", "SYS",
    ];
    // 原生版本每行16个信号名称
    for chunk in signals.chunks(16) {
        println!("{}", chunk.join(" "));
    }
}

/// 打印信号表格（每行7列，与原生 skill 兼容）
fn print_signal_table() {
    let signals: [(i32, &str); 31] = [
        (1, "HUP"),
        (2, "INT"),
        (3, "QUIT"),
        (4, "ILL"),
        (5, "TRAP"),
        (6, "ABRT"),
        (7, "BUS"),
        (8, "FPE"),
        (9, "KILL"),
        (10, "USR1"),
        (11, "SEGV"),
        (12, "USR2"),
        (13, "PIPE"),
        (14, "ALRM"),
        (15, "TERM"),
        (16, "STKFLT"),
        (17, "CHLD"),
        (18, "CONT"),
        (19, "STOP"),
        (20, "TSTP"),
        (21, "TTIN"),
        (22, "TTOU"),
        (23, "URG"),
        (24, "XCPU"),
        (25, "XFSZ"),
        (26, "VTALRM"),
        (27, "PROF"),
        (28, "WINCH"),
        (29, "POLL"),
        (30, "PWR"),
        (31, "SYS"),
    ];

    let total = signals.len();
    // 原生版本每行7列，格式为 "%2d %-8s"（11字符宽）
    // 非最后一行的最后一个条目不需要尾随空格
    // 最后一行的所有条目都保持11字符宽度
    for (row_idx, chunk) in signals.chunks(7).enumerate() {
        let is_last_row = (row_idx + 1) * 7 >= total;
        let mut line = String::new();
        for (col_idx, (num, name)) in chunk.iter().enumerate() {
            let is_last_in_row = col_idx == chunk.len() - 1;
            if is_last_in_row && !is_last_row {
                // 非最后一行的最后一个条目，不需要尾随空格
                line.push_str(&format!("{:2} {}", num, name));
            } else {
                // 其他条目，需要填充到11字符
                line.push_str(&format!("{:2} {:<8}", num, name));
            }
        }
        println!("{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_args_signal_number() {
        let args = vec!["skill".to_string(), "-9".to_string(), "root".to_string()];
        let (result, signal, missing) = preprocess_args(args);
        assert_eq!(result, vec!["skill".to_string(), "root".to_string()]);
        assert_eq!(signal, Some("9".to_string()));
        assert_eq!(missing, None);
    }

    #[test]
    fn test_preprocess_args_signal_name() {
        let args = vec!["skill".to_string(), "-TERM".to_string(), "root".to_string()];
        let (result, signal, missing) = preprocess_args(args);
        assert_eq!(result, vec!["skill".to_string(), "root".to_string()]);
        assert_eq!(signal, Some("TERM".to_string()));
        assert_eq!(missing, None);
    }

    #[test]
    fn test_preprocess_args_signal_with_sig_prefix() {
        let args = vec![
            "skill".to_string(),
            "-SIGKILL".to_string(),
            "root".to_string(),
        ];
        let (result, signal, missing) = preprocess_args(args);
        assert_eq!(result, vec!["skill".to_string(), "root".to_string()]);
        assert_eq!(signal, Some("SIGKILL".to_string()));
        assert_eq!(missing, None);
    }

    #[test]
    fn test_preprocess_args_no_signal() {
        let args = vec![
            "skill".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-v".to_string(),
        ];
        let (result, signal, missing) = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "skill".to_string(),
                "-u".to_string(),
                "root".to_string(),
                "-v".to_string()
            ]
        );
        assert_eq!(signal, None);
        assert_eq!(missing, None);
    }

    #[test]
    fn test_preprocess_args_long_option() {
        let args = vec![
            "skill".to_string(),
            "--signal".to_string(),
            "KILL".to_string(),
        ];
        let (result, signal, missing) = preprocess_args(args);
        // 长选项不应被修改
        assert_eq!(
            result,
            vec![
                "skill".to_string(),
                "--signal".to_string(),
                "KILL".to_string()
            ]
        );
        assert_eq!(signal, None);
        assert_eq!(missing, None);
    }

    #[test]
    fn test_is_signal_format_number() {
        assert!(is_signal_format("9"));
        assert!(is_signal_format("15"));
        assert!(is_signal_format("1"));
        assert!(is_signal_format("31"));
        assert!(!is_signal_format("0"));
        assert!(!is_signal_format("32"));
        assert!(!is_signal_format("100"));
    }

    #[test]
    fn test_is_signal_format_name() {
        assert!(is_signal_format("TERM"));
        assert!(is_signal_format("KILL"));
        assert!(is_signal_format("HUP"));
        assert!(is_signal_format("SIGTERM"));
        assert!(is_signal_format("SIGKILL"));
        assert!(!is_signal_format("INVALID"));
        assert!(!is_signal_format("foo"));
    }

    #[test]
    fn test_normalize_tty_number() {
        // 原生 skill 不接受纯数字格式
        assert_eq!(normalize_tty("0"), None);
        assert_eq!(normalize_tty("1"), None);
        assert_eq!(normalize_tty("10"), None);
    }

    #[test]
    fn test_normalize_tty_pts() {
        assert_eq!(normalize_tty("pts/0"), Some("pts/0".to_string()));
        assert_eq!(normalize_tty("pts/1"), Some("pts/1".to_string()));
    }

    #[test]
    fn test_normalize_tty_dev_path() {
        // 原生 skill 不接受 /dev/ 前缀
        assert_eq!(normalize_tty("/dev/pts/0"), None);
        assert_eq!(normalize_tty("/dev/tty1"), None);
    }

    #[test]
    fn test_normalize_tty_tty() {
        assert_eq!(normalize_tty("tty1"), Some("tty1".to_string()));
        assert_eq!(normalize_tty("tty0"), Some("tty0".to_string()));
    }

    #[test]
    fn test_parse_from_empty_args() {
        let args = vec!["skill".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_from_signal_number() {
        let args = vec![
            "skill".to_string(),
            "-9".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_parse_from_signal_name() {
        let args = vec![
            "skill".to_string(),
            "-TERM".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_parse_from_user_option() {
        let args = vec!["skill".to_string(), "-u".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
    }

    #[test]
    fn test_parse_from_tty_option() {
        let args = vec!["skill".to_string(), "-t".to_string(), "pts/0".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_from_command_option() {
        let args = vec!["skill".to_string(), "-c".to_string(), "bash".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
    }

    #[test]
    fn test_parse_from_pid_option() {
        let args = vec!["skill".to_string(), "-p".to_string(), "1234".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.pids, vec![1234]);
    }

    #[test]
    fn test_parse_from_verbose_option() {
        let args = vec![
            "skill".to_string(),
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
            "skill".to_string(),
            "-i".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.interactive);
    }

    #[test]
    fn test_parse_from_positional_command() {
        // 位置参数被视为命令名称，而不是用户名
        let args = vec!["skill".to_string(), "bash".to_string(), "vim".to_string()];
        let result = parse_from(args);
        if let Err(e) = &result {
            eprintln!("Error: {:?}", e);
        }
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.commands,
            vec!["bash".to_string(), "vim".to_string()]
        );
    }

    #[test]
    fn test_parse_from_positional_with_signal() {
        // 位置参数被视为命令名称，而不是用户名
        let args = vec!["skill".to_string(), "-9".to_string(), "bash".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
    }

    #[test]
    fn test_parse_from_default_signal() {
        let args = vec!["skill".to_string(), "-u".to_string(), "root".to_string()];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_print_signal_list_no_panic() {
        print_signal_list();
    }

    #[test]
    fn test_print_signal_table_no_panic() {
        print_signal_table();
    }

    // === 选项组合测试 ===

    #[test]
    fn test_parse_from_multiple_users() {
        // 注意：这个测试只使用 root 用户，因为其他用户可能不存在
        let args = vec![
            "skill".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.criteria.users,
            vec!["root".to_string(), "root".to_string()]
        );
    }

    #[test]
    fn test_parse_from_multiple_ttys() {
        let args = vec![
            "skill".to_string(),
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
            "skill".to_string(),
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
            "skill".to_string(),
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

    #[test]
    fn test_parse_from_mixed_options() {
        let args = vec![
            "skill".to_string(),
            "-9".to_string(),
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
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
        assert!(config.verbose);
    }

    #[test]
    fn test_parse_from_user_tty_combination() {
        let args = vec![
            "skill".to_string(),
            "-u".to_string(),
            "root".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_from_tty_normalization_in_combination() {
        let args = vec![
            "skill".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
            "-t".to_string(),
            "pts/1".to_string(),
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

    #[test]
    fn test_parse_from_verbose_interactive_combination() {
        let args = vec![
            "skill".to_string(),
            "-v".to_string(),
            "-i".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert!(config.interactive);
    }

    #[test]
    fn test_parse_from_sigkill_short_format() {
        let args = vec![
            "skill".to_string(),
            "-SIGKILL".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_parse_from_sighup_short_format() {
        let args = vec![
            "skill".to_string(),
            "-1".to_string(),
            "-u".to_string(),
            "root".to_string(),
        ];
        let result = parse_from(args);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 1);
        assert_eq!(config.signal.name, "HUP");
    }

    #[test]
    fn test_extract_invalid_value() {
        // 测试提取无效值
        let err_msg =
            "error: invalid value 'invalid' for '--pid <PID>': invalid digit found in string";
        assert_eq!(extract_invalid_value(err_msg), Some("invalid".to_string()));

        let err_msg2 =
            "error: invalid value 'abc' for '--pid <PID>': invalid digit found in string";
        assert_eq!(extract_invalid_value(err_msg2), Some("abc".to_string()));

        // 测试没有无效值的情况
        let err_msg3 = "some other error message";
        assert_eq!(extract_invalid_value(err_msg3), None);
    }

    // === TTY 验证测试 ===

    #[test]
    fn test_normalize_tty_invalid_format() {
        // 无效的 TTY 名称应该被拒绝
        assert_eq!(normalize_tty("invalid999"), None);
        assert_eq!(normalize_tty("xyz"), None);
        assert_eq!(normalize_tty("abc123"), None);
    }

    #[test]
    fn test_normalize_tty_console() {
        // console 是有效的
        assert_eq!(normalize_tty("console"), Some("console".to_string()));
    }

    #[test]
    fn test_normalize_tty_tty_s() {
        // ttyS[0-9]+ 格式应该有效
        assert_eq!(normalize_tty("ttyS0"), Some("ttyS0".to_string()));
        assert_eq!(normalize_tty("ttyS1"), Some("ttyS1".to_string()));
        assert_eq!(normalize_tty("ttyS10"), Some("ttyS10".to_string()));
    }

    #[test]
    fn test_normalize_tty_invalid_pts() {
        // pts/ 后面必须跟数字
        assert_eq!(normalize_tty("pts/"), None);
        assert_eq!(normalize_tty("pts/abc"), None);
        assert_eq!(normalize_tty("pts/x1"), None);
    }

    #[test]
    fn test_normalize_tty_invalid_tty() {
        // tty 后面必须跟数字或 S+数字
        assert_eq!(normalize_tty("tty"), None);
        assert_eq!(normalize_tty("ttyX"), None);
        assert_eq!(normalize_tty("ttyS"), None);
        assert_eq!(normalize_tty("ttySx"), None);
    }
}
