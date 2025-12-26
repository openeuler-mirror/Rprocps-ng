//! 命令行参数解析
//!
//! 使用 clap 解析命令行参数，完全对齐原生 pkill。
//!
//! # 支持的选项
//!
//! - `-<sig>`: 短格式信号（如 `-9`, `-TERM`）
//! - `--signal <sig>`: 指定要发送的信号
//! - `-H, --require-handler`: 仅向有信号处理器的进程发送信号
//! - `-q, --queue <value>`: 使用 sigqueue 发送信号并传递整数值
//! - `-e, --echo`: 显示被信号影响的进程
//! - `-c, --count`: 输出匹配进程数量
//! - `-f, --full`: 匹配完整命令行
//! - `-g, --pgroup`: 按进程组过滤
//! - `-G, --group`: 按真实组 ID 过滤
//! - `-i, --ignore-case`: 大小写不敏感匹配
//! - `-n, --newest`: 仅选择最新进程
//! - `-o, --oldest`: 仅选择最旧进程
//! - `-O, --older`: 仅选择启动超过指定秒数的进程
//! - `-P, --parent`: 按父进程 ID 过滤
//! - `-s, --session`: 按会话 ID 过滤
//! - `-t, --terminal`: 按终端过滤
//! - `-u, --euid`: 按有效用户 ID 过滤
//! - `-U, --uid`: 按真实用户 ID 过滤
//! - `-x, --exact`: 精确匹配进程名
//! - `-F, --pidfile`: 从文件读取 PID
//! - `-L, --logpidfile`: PID 文件未锁定时失败
//! - `-r, --runstates`: 按运行状态过滤
//! - `-A, --ignore-ancestors`: 排除祖先进程
//! - `--cgroup`: 按 cgroup v2 名称过滤
//! - `--ns`: 按命名空间过滤
//! - `--nslist`: 指定 --ns 检查的命名空间类型
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息

use clap::Parser;

use crate::config::Config;
use crate::error::{PkillError, Result};
use crate::types::Signal;

/// pkill 命令行参数
///
/// 根据名称和其他属性向进程发送信号。
#[derive(Parser, Debug, Default)]
#[command(
    name = "pkill",
    version,
    disable_help_flag = true,    // 禁用默认 help，使用自定义格式对齐原生 pkill
    disable_version_flag = false, // 保留默认 version
)]
pub struct Cli {
    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 要发送的信号（数字或名称）
    #[arg(long = "signal", value_name = "sig")]
    pub signal: Option<String>,

    /// 仅向有信号处理器的进程发送信号
    #[arg(short = 'H', long = "require-handler")]
    pub require_handler: bool,

    /// 使用 sigqueue 发送信号并传递整数值
    #[arg(
        short = 'q',
        long = "queue",
        value_name = "value",
        allow_hyphen_values = true
    )]
    pub queue: Option<String>,

    /// 显示被信号影响的进程
    #[arg(short = 'e', long = "echo")]
    pub echo: bool,

    /// 输出匹配进程数量
    #[arg(short = 'c', long = "count")]
    pub count: bool,

    /// 匹配完整命令行
    #[arg(short = 'f', long = "full")]
    pub full: bool,

    /// 按进程组过滤
    #[arg(short = 'g', long = "pgroup", value_name = "PGID,...")]
    pub pgroup: Option<String>,

    /// 按真实组 ID 过滤
    #[arg(short = 'G', long = "group", value_name = "GID,...")]
    pub group: Option<String>,

    /// 大小写不敏感匹配
    #[arg(short = 'i', long = "ignore-case")]
    pub ignore_case: bool,

    /// 仅选择最新进程
    #[arg(short = 'n', long = "newest")]
    pub newest: bool,

    /// 仅选择最旧进程
    #[arg(short = 'o', long = "oldest")]
    pub oldest: bool,

    /// 仅选择启动超过指定秒数的进程
    #[arg(short = 'O', long = "older", value_name = "seconds")]
    pub older: Option<u64>,

    /// 按父进程 ID 过滤
    #[arg(short = 'P', long = "parent", value_name = "PPID,...")]
    pub parent: Option<String>,

    /// 按会话 ID 过滤
    #[arg(short = 's', long = "session", value_name = "SID,...")]
    pub session: Option<String>,

    /// 按终端过滤
    #[arg(short = 't', long = "terminal", value_name = "tty,...")]
    pub terminal: Option<String>,

    /// 按有效用户 ID 过滤
    #[arg(short = 'u', long = "euid", value_name = "ID,...")]
    pub euid: Option<String>,

    /// 按真实用户 ID 过滤
    #[arg(short = 'U', long = "uid", value_name = "ID,...")]
    pub uid: Option<String>,

    /// 精确匹配进程名
    #[arg(short = 'x', long = "exact")]
    pub exact: bool,

    /// 从文件读取 PID
    #[arg(short = 'F', long = "pidfile", value_name = "file")]
    pub pidfile: Option<String>,

    /// PID 文件未锁定时失败
    #[arg(short = 'L', long = "logpidfile")]
    pub logpidfile: bool,

    /// 按运行状态过滤
    #[arg(short = 'r', long = "runstates", value_name = "state")]
    pub runstates: Option<String>,

    /// 排除祖先进程
    #[arg(short = 'A', long = "ignore-ancestors")]
    pub ignore_ancestors: bool,

    /// 按 cgroup v2 名称过滤
    #[arg(long = "cgroup", value_name = "name,...")]
    pub cgroup: Option<String>,

    /// 按命名空间过滤
    #[arg(long = "ns", value_name = "PID")]
    pub ns: Option<i32>,

    /// 指定 --ns 检查的命名空间类型
    #[arg(long = "nslist", value_name = "ns,...")]
    pub nslist: Option<String>,

    /// 匹配模式
    #[arg(value_name = "pattern")]
    pub pattern: Option<String>,
}

/// 打印帮助信息
///
/// 输出格式与原生 pkill --help 完全一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" pkill [options] <pattern>");
    println!();
    println!("Options:");
    println!(" -<sig>                    signal to send (either number or name)");
    println!(" -H, --require-handler     match only if signal handler is present");
    println!(" -q, --queue <value>       integer value to be sent with the signal");
    println!(" -e, --echo                display what is killed");
    println!(" -c, --count               count of matching processes");
    println!(" -f, --full                use full process name to match");
    println!(" -g, --pgroup <PGID,...>   match listed process group IDs");
    println!(" -G, --group <GID,...>     match real group IDs");
    println!(" -i, --ignore-case         match case insensitively");
    println!(" -n, --newest              select most recently started");
    println!(" -o, --oldest              select least recently started");
    println!(" -O, --older <seconds>     select where older than seconds");
    println!(" -P, --parent <PPID,...>   match only child processes of the given parent");
    println!(" -s, --session <SID,...>   match session IDs");
    println!("     --signal <sig>        signal to send (either number or name)");
    println!(" -t, --terminal <tty,...>  match by controlling terminal");
    println!(" -u, --euid <ID,...>       match by effective IDs");
    println!(" -U, --uid <ID,...>        match by real IDs");
    println!(" -x, --exact               match exactly with the command name");
    println!(" -F, --pidfile <file>      read PIDs from file");
    println!(" -L, --logpidfile          fail if PID file is not locked");
    println!(" -r, --runstates <state>   match runstates [D,S,Z,...]");
    println!(" -A, --ignore-ancestors    exclude our ancestors from results");
    println!(" --cgroup <grp,...>        match by cgroup v2 names");
    println!(" --ns <PID>                match the processes that belong to the same");
    println!("                           namespace as <pid>");
    println!(" --nslist <ns,...>         list which namespaces will be considered for");
    println!("                           the --ns option.");
    println!("                           Available namespaces: ipc, mnt, net, pid, user, uts");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see pgrep(1).");
}

/// 打印帮助信息到标准错误
///
/// 用于错误情况下（如互斥选项冲突）输出帮助信息。
/// 与系统 pkill 行为一致，错误时帮助信息输出到 stderr。
pub fn print_help_stderr() {
    eprintln!("Usage:");
    eprintln!(" pkill [options] <pattern>");
    eprintln!();
    eprintln!("Options:");
    eprintln!(" -<sig>                    signal to send (either number or name)");
    eprintln!(" -H, --require-handler     match only if signal handler is present");
    eprintln!(" -q, --queue <value>       integer value to be sent with the signal");
    eprintln!(" -e, --echo                display what is killed");
    eprintln!(" -c, --count               count of matching processes");
    eprintln!(" -f, --full                use full process name to match");
    eprintln!(" -g, --pgroup <PGID,...>   match listed process group IDs");
    eprintln!(" -G, --group <GID,...>     match real group IDs");
    eprintln!(" -i, --ignore-case         match case insensitively");
    eprintln!(" -n, --newest              select most recently started");
    eprintln!(" -o, --oldest              select least recently started");
    eprintln!(" -O, --older <seconds>     select where older than seconds");
    eprintln!(" -P, --parent <PPID,...>   match only child processes of the given parent");
    eprintln!(" -s, --session <SID,...>   match session IDs");
    eprintln!("     --signal <sig>        signal to send (either number or name)");
    eprintln!(" -t, --terminal <tty,...>  match by controlling terminal");
    eprintln!(" -u, --euid <ID,...>       match by effective IDs");
    eprintln!(" -U, --uid <ID,...>        match by real IDs");
    eprintln!(" -x, --exact               match exactly with the command name");
    eprintln!(" -F, --pidfile <file>      read PIDs from file");
    eprintln!(" -L, --logpidfile          fail if PID file is not locked");
    eprintln!(" -r, --runstates <state>   match runstates [D,S,Z,...]");
    eprintln!(" -A, --ignore-ancestors    exclude our ancestors from results");
    eprintln!(" --cgroup <grp,...>        match by cgroup v2 names");
    eprintln!(" --ns <PID>                match the processes that belong to the same");
    eprintln!("                           namespace as <pid>");
    eprintln!(" --nslist <ns,...>         list which namespaces will be considered for");
    eprintln!("                           the --ns option.");
    eprintln!("                           Available namespaces: ipc, mnt, net, pid, user, uts");
    eprintln!();
    eprintln!(" -h, --help     display this help and exit");
    eprintln!(" -V, --version  output version information and exit");
    eprintln!();
    eprintln!("For more details see pgrep(1).");
}

/// 预处理命令行参数，将传统信号格式转换为标准格式
///
/// 例如：`-9` -> `--signal 9`，`-TERM` -> `--signal TERM`
///
/// 注意：为了与原生 pkill 兼容，`-q` 后面的信号格式参数的解释取决于上下文：
/// - 如果信号格式后面紧跟的是非选项参数，则信号格式被解释为信号
/// - 如果信号格式后面紧跟的是选项（以 `-` 开头），则信号格式被当作 `-q` 的值
///
/// # 参数
///
/// * `args` - 原始命令行参数
///
/// # 返回
///
/// 处理后的参数列表
fn preprocess_args(args: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    let mut i = 0;
    let mut deferred_queue: Option<usize> = None; // 记录 -q 在 result 中的位置

    while i < args.len() {
        let arg = &args[i];

        // 检查是否是需要值的选项（不包括 -q/--queue）
        if is_option_expecting_value_strict(arg) {
            result.push(arg.clone());
            i += 1;
            // 跳过下一个参数（选项的值）
            if i < args.len() {
                result.push(args[i].clone());
                i += 1;
            }
            continue;
        }

        // 检查是否是 -q 或 --queue
        if arg == "-q" || arg == "--queue" {
            deferred_queue = Some(result.len());
            result.push(arg.clone());
            i += 1;

            // 处理 -q 后面的参数
            if i < args.len() {
                let next_arg = &args[i];

                // 检查是否是信号格式
                if next_arg.starts_with('-') && next_arg.len() > 1 && !next_arg.starts_with("--") {
                    let rest = &next_arg[1..];
                    if is_signal_format(rest) {
                        // 检查信号格式后面的参数
                        let after_signal = if i + 1 < args.len() {
                            Some(&args[i + 1])
                        } else {
                            None
                        };

                        // 如果后面是选项（以 `-` 开头），则信号格式作为 -q 的值
                        // 如果后面是非选项或没有更多参数，则信号格式被解释为信号
                        if let Some(after) = after_signal {
                            if after.starts_with('-') {
                                // 后面是选项，信号格式作为 -q 的值
                                result.push(next_arg.clone());
                                deferred_queue = None;
                                i += 1;
                                continue;
                            }
                        }

                        // 后面是非选项或没有更多参数，信号格式被解释为信号
                        // 把信号插入到 -q 之前
                        if let Some(queue_pos) = deferred_queue {
                            result.insert(queue_pos, rest.to_string());
                            result.insert(queue_pos, "--signal".to_string());
                        }
                        i += 1;
                        // -q 仍然等待值，继续处理
                        continue;
                    }
                }

                // 非信号格式，直接作为 -q 的值
                result.push(next_arg.clone());
                deferred_queue = None;
                i += 1;
            }
            continue;
        }

        // 检查是否是传统信号格式（如 -9, -TERM, -SIGKILL）
        if arg.starts_with('-') && arg.len() > 1 && !arg.starts_with("--") {
            let rest = &arg[1..];
            if is_signal_format(rest) {
                // 转换为 --signal <signal> 格式
                result.push("--signal".to_string());
                result.push(rest.to_string());
                i += 1;
                continue;
            }
        }

        result.push(arg.clone());
        i += 1;
    }

    result
}

/// 检查选项是否需要一个值参数（不包括 -q/--queue）
///
/// 这些选项的值不应该被转换为信号。
/// 注意：-q/--queue 单独处理，因为原生 pkill 会将信号格式优先解释为信号。
///
/// # 参数
///
/// * `arg` - 命令行参数
///
/// # 返回
///
/// 如果选项需要值参数返回 true
fn is_option_expecting_value_strict(arg: &str) -> bool {
    // 需要值的短选项（不包括 -q，单独处理）
    let short_options_with_value = ["-O", "-g", "-G", "-P", "-s", "-t", "-u", "-U", "-F", "-r"];
    // 需要值的长选项（不包括 --queue）
    let long_options_with_value = [
        "--older",
        "--pgroup",
        "--group",
        "--parent",
        "--session",
        "--terminal",
        "--euid",
        "--uid",
        "--pidfile",
        "--runstates",
        "--signal",
        "--cgroup",
        "--ns",
        "--nslist",
    ];

    short_options_with_value.contains(&arg) || long_options_with_value.contains(&arg)
}

/// 检查字符串是否是信号格式（数字或信号名称）
///
/// # 参数
///
/// * `s` - 要检查的字符串
///
/// # 返回
///
/// 如果是有效的信号格式返回 true
fn is_signal_format(s: &str) -> bool {
    // 纯数字（非负整数），原生 pkill 接受任意非负信号编号
    if let Ok(num) = s.parse::<i32>() {
        return num >= 0;
    }

    // 信号名称（如 TERM, KILL, SIGTERM, SIGKILL）
    Signal::from_name(s).is_some()
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(PkillError)`: 解析错误
///
/// # 示例
///
/// ```rust,no_run
/// use pkill::cli;
///
/// match cli::parse() {
///     Ok(config) => {
///         println!("Pattern: {}", config.pattern);
///     }
///     Err(e) => {
///         eprintln!("{}", e);
///         std::process::exit(2);
///     }
/// }
/// ```
pub fn parse() -> Result<Config> {
    let args: Vec<String> = std::env::args().collect();
    parse_from(args)
}

/// 从给定参数解析配置
///
/// 用于测试和自定义参数来源。
///
/// # 参数
///
/// * `args` - 参数列表
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(PkillError)`: 解析错误
pub fn parse_from(args: Vec<String>) -> Result<Config> {
    // 预处理参数，转换传统信号格式
    let processed_args = preprocess_args(args);

    // 使用 clap 解析
    let cli = match Cli::try_parse_from(processed_args) {
        Ok(cli) => cli,
        Err(e) => {
            // clap 会自动处理 --version 选项并输出版本信息
            if e.kind() == clap::error::ErrorKind::DisplayVersion {
                e.print().ok();
                std::process::exit(0);
            }
            return Err(PkillError::InvalidArgument(e.to_string()));
        }
    };

    // 处理帮助请求
    if cli.help {
        print_help();
        std::process::exit(0);
    }

    // 验证必须有匹配条件
    validate_pattern_required(&cli)?;

    // 从 Cli 构建 Config
    Config::from_cli(&cli)
}

/// 验证必须有模式参数或过滤条件
///
/// 如果没有模式参数，且没有任何过滤条件，则报错。
/// 与原生 pkill 行为一致。
///
/// # 参数
///
/// * `cli` - 解析后的命令行参数
///
/// # 返回
///
/// 成功时返回 `Ok(())`，失败时返回 `NoMatchingCriteria` 错误
fn validate_pattern_required(cli: &Cli) -> Result<()> {
    // 如果没有模式参数，且没有任何过滤条件，则报错
    if cli.pattern.is_none() {
        // 检查是否有任何过滤条件
        let has_filter = cli.euid.is_some()
            || cli.uid.is_some()
            || cli.pgroup.is_some()
            || cli.group.is_some()
            || cli.terminal.is_some()
            || cli.parent.is_some()
            || cli.session.is_some()
            || cli.runstates.is_some()
            || cli.pidfile.is_some()
            || cli.ns.is_some()
            || cli.cgroup.is_some();

        if !has_filter {
            return Err(PkillError::NoMatchingCriteria);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{MatchMode, SelectMode};

    // ==================== preprocess_args 测试 ====================

    #[test]
    fn test_preprocess_args_signal_number() {
        let args = vec!["pkill".to_string(), "-9".to_string(), "bash".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "9".to_string(),
                "bash".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_signal_name() {
        let args = vec!["pkill".to_string(), "-TERM".to_string(), "bash".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "TERM".to_string(),
                "bash".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_signal_with_sig_prefix() {
        let args = vec![
            "pkill".to_string(),
            "-SIGKILL".to_string(),
            "bash".to_string(),
        ];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "SIGKILL".to_string(),
                "bash".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_no_signal() {
        let args = vec!["pkill".to_string(), "-f".to_string(), "bash".to_string()];
        let result = preprocess_args(args);
        // -f 不是信号，应该保持不变
        assert_eq!(
            result,
            vec!["pkill".to_string(), "-f".to_string(), "bash".to_string()]
        );
    }

    #[test]
    fn test_preprocess_args_long_option() {
        let args = vec![
            "pkill".to_string(),
            "--signal".to_string(),
            "KILL".to_string(),
        ];
        let result = preprocess_args(args);
        // 长选项不应被修改
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "KILL".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_signal_15() {
        let args = vec!["pkill".to_string(), "-15".to_string(), "bash".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "15".to_string(),
                "bash".to_string()
            ]
        );
    }

    #[test]
    fn test_preprocess_args_signal_hup() {
        let args = vec!["pkill".to_string(), "-HUP".to_string(), "bash".to_string()];
        let result = preprocess_args(args);
        assert_eq!(
            result,
            vec![
                "pkill".to_string(),
                "--signal".to_string(),
                "HUP".to_string(),
                "bash".to_string()
            ]
        );
    }

    // ==================== is_signal_format 测试 ====================

    #[test]
    fn test_is_signal_format_number() {
        assert!(is_signal_format("0")); // 信号 0 用于检查进程是否存在
        assert!(is_signal_format("9"));
        assert!(is_signal_format("15"));
        assert!(is_signal_format("1"));
        assert!(is_signal_format("31"));
        assert!(is_signal_format("32")); // 实时信号
        assert!(is_signal_format("64")); // 最大实时信号
        assert!(is_signal_format("65")); // 原生 pkill 接受任意非负信号编号
        assert!(is_signal_format("999")); // 原生 pkill 接受任意非负信号编号
        assert!(!is_signal_format("-1")); // 负数无效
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
    fn test_is_signal_format_short_options() {
        // 这些是短选项，不是信号
        assert!(!is_signal_format("f"));
        assert!(!is_signal_format("e"));
        assert!(!is_signal_format("c"));
        assert!(!is_signal_format("x"));
    }

    // ==================== parse_from 测试 ====================

    #[test]
    fn test_parse_from_pattern_only() {
        let result = parse_from(vec!["pkill".to_string(), "bash".to_string()]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.pattern, "bash");
        assert_eq!(config.signal.number, 15); // 默认 SIGTERM
    }

    #[test]
    fn test_parse_from_signal_number() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-9".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_parse_from_signal_name() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-TERM".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_parse_from_signal_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "--signal".to_string(),
            "KILL".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
    }

    #[test]
    fn test_parse_from_full_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-f".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_parse_from_exact_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-x".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.exact);
    }

    #[test]
    fn test_parse_from_ignore_case_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-i".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.ignore_case);
    }

    #[test]
    fn test_parse_from_newest_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-n".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_parse_from_oldest_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-o".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_parse_from_echo_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-e".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.echo);
    }

    #[test]
    fn test_parse_from_count_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-c".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.count);
    }

    #[test]
    fn test_parse_from_queue_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-q".to_string(),
            "42".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.queue_value, Some(42));
    }

    #[test]
    fn test_parse_from_require_handler_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-H".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.require_handler);
    }

    #[test]
    fn test_parse_from_older_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-O".to_string(),
            "60".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.older_than, Some(60));
    }

    // ==================== 过滤选项测试 ====================

    #[test]
    fn test_parse_from_euid_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-u".to_string(),
            "1000".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_from_uid_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-U".to_string(),
            "0".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_parse_from_pgroup_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-g".to_string(),
            "100".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.pgroups, vec![100]);
    }

    #[test]
    fn test_parse_from_terminal_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-t".to_string(),
            "pts/0".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_from_parent_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-P".to_string(),
            "1".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_from_session_option() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-s".to_string(),
            "1000".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.sids, vec![1000]);
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_parse_from_multiple_options() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-9".to_string(),
            "-f".to_string(),
            "-x".to_string(),
            "-i".to_string(),
            "-e".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
        assert!(config.exact);
        assert!(config.ignore_case);
        assert!(config.echo);
    }

    #[test]
    fn test_parse_from_multiple_filters() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-u".to_string(),
            "1000".to_string(),
            "-P".to_string(),
            "1".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_from_comma_separated_uids() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-u".to_string(),
            "1000,1001".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000, 1001]);
    }

    #[test]
    fn test_parse_from_comma_separated_ppids() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-P".to_string(),
            "1,2,3".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ppids, vec![1, 2, 3]);
    }

    // ==================== 长选项测试 ====================

    #[test]
    fn test_parse_from_long_options() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "--signal".to_string(),
            "KILL".to_string(),
            "--full".to_string(),
            "--exact".to_string(),
            "--ignore-case".to_string(),
            "--newest".to_string(),
            "--echo".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
        assert!(config.exact);
        assert!(config.ignore_case);
        assert_eq!(config.select_mode, SelectMode::Newest);
        assert!(config.echo);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_parse_from_invalid_signal() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "--signal".to_string(),
            "INVALID".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_from_invalid_uid() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-u".to_string(),
            "nonexistent_user_xyz".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_from_invalid_pgroup() {
        let result = parse_from(vec![
            "pkill".to_string(),
            "-g".to_string(),
            "abc".to_string(),
            "bash".to_string(),
        ]);
        assert!(result.is_err());
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_parse_from_default_signal() {
        let result = parse_from(vec!["pkill".to_string(), "bash".to_string()]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_parse_from_default_match_mode() {
        let result = parse_from(vec!["pkill".to_string(), "bash".to_string()]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.match_mode, MatchMode::ProcessName);
    }

    #[test]
    fn test_parse_from_default_select_mode() {
        let result = parse_from(vec!["pkill".to_string(), "bash".to_string()]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::All);
    }

    // ==================== Cli 结构测试 ====================

    #[test]
    fn test_cli_default() {
        let cli = Cli::default();
        assert!(!cli.help);
        assert!(cli.signal.is_none());
        assert!(!cli.require_handler);
        assert!(cli.queue.is_none());
        assert!(!cli.echo);
        assert!(!cli.count);
        assert!(!cli.full);
        assert!(cli.pgroup.is_none());
        assert!(cli.group.is_none());
        assert!(!cli.ignore_case);
        assert!(!cli.newest);
        assert!(!cli.oldest);
        assert!(cli.older.is_none());
        assert!(cli.parent.is_none());
        assert!(cli.session.is_none());
        assert!(cli.terminal.is_none());
        assert!(cli.euid.is_none());
        assert!(cli.uid.is_none());
        assert!(!cli.exact);
        assert!(cli.pidfile.is_none());
        assert!(!cli.logpidfile);
        assert!(cli.runstates.is_none());
        assert!(!cli.ignore_ancestors);
        assert!(cli.cgroup.is_none());
        assert!(cli.ns.is_none());
        assert!(cli.nslist.is_none());
        assert!(cli.pattern.is_none());
    }

    // ==================== print_help 和 print_version 测试 ====================

    #[test]
    fn test_print_help_no_panic() {
        // 只测试不会 panic
        print_help();
    }

    // ==================== NoMatchingCriteria 测试 ====================

    #[test]
    fn test_parse_from_no_pattern_no_filter() {
        // 没有模式参数且没有过滤条件，应该返回 NoMatchingCriteria 错误
        let result = parse_from(vec!["pkill".to_string()]);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            PkillError::NoMatchingCriteria
        ));
    }

    #[test]
    fn test_parse_from_no_pattern_with_count() {
        // 只有 -c 选项，没有模式参数，应该返回 NoMatchingCriteria 错误
        let result = parse_from(vec!["pkill".to_string(), "-c".to_string()]);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            PkillError::NoMatchingCriteria
        ));
    }

    #[test]
    fn test_parse_from_no_pattern_with_filter() {
        // 没有模式参数但有过滤条件，应该成功
        let result = parse_from(vec![
            "pkill".to_string(),
            "-u".to_string(),
            "1000".to_string(),
        ]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_from_queue_negative_value_no_pattern() {
        // 测试 --queue -1 xyznoexist 的情况
        // -1 被解释为信号，xyznoexist 变成 --queue 的值，没有模式参数
        // 应该返回 NoMatchingCriteria 错误
        let result = parse_from(vec![
            "pkill".to_string(),
            "-c".to_string(),
            "--queue".to_string(),
            "-1".to_string(),
            "xyznoexist".to_string(),
        ]);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            PkillError::NoMatchingCriteria
        ));
    }
}
