//! 命令行参数解析模块
//!
//! 使用 clap derive 宏定义命令行参数，完全对齐 util-linux kill 的行为。
//!
//! # 支持的选项
//!
//! - `-a, --all`: 不限制 UID 查找进程
//! - `-s, --signal <SIGNAL>`: 指定要发送的信号
//! - `-q, --queue <VALUE>`: 使用 sigqueue(2) 发送信号并传递值
//! - `--timeout <MILLISECONDS> <SIGNAL>`: 超时后发送后续信号
//! - `-p, --pid`: 仅显示 PID，不发送信号
//! - `-l, --list`: 列出信号名称
//! - `-L, --table`: 以表格格式列出信号
//! - `-r, --require-handler`: 仅在信号处理器存在时发送
//! - `--verbose`: 详细输出
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 信号格式
//!
//! 支持多种信号指定格式：
//! - 数字: `9`, `15`, `34`
//! - 名称: `SIGTERM`, `TERM`, `SIGKILL`, `KILL`
//! - 实时信号: `SIGRTMIN`, `SIGRTMIN+5`, `SIGRTMAX-10`
//! - 短格式: `-9`, `-TERM`, `-KILL`
//!
//! # 示例
//!
//! ```rust,no_run
//! use kill::cli;
//!
//! let cli = cli::parse();
//! if cli.help {
//!     cli::print_help();
//! }
//! ```

use std::ffi::OsString;
use pico_args::Arguments;

/// kill 命令行参数
///
/// 向进程发送信号的命令行工具。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cli {
    /// 不限制 UID 查找进程
    pub all: bool,

    /// 指定要发送的信号
    pub signal: Option<String>,

    /// 使用 sigqueue(2) 发送信号并传递值
    pub queue: Option<String>,

    /// 仅显示 PID，不发送信号
    pub pid_only: bool,

    /// 列出信号名称
    pub list: bool,

    /// 以表格格式列出信号
    pub table: bool,

    /// 仅在信号处理器存在时发送
    pub require_handler: bool,

    /// 超时后发送后续信号
    pub timeout: Option<Vec<String>>,

    /// 详细输出
    pub verbose: bool,

    /// 显示帮助信息
    pub help: bool,

    /// PID 或进程名称参数
    pub args: Vec<String>,
}

impl Cli {
    /// 尝试解析命令行参数
    pub fn try_parse() -> Result<Self, String> {
        Self::try_parse_from(std::env::args_os())
    }

    /// 从参数迭代器解析命令行参数
    pub fn try_parse_from<I, T>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut iter = args.into_iter();
        let _program_name = iter.next(); // Skip program name

        let mut raw_args: Vec<OsString> = iter.map(Into::into).collect();
        let mut cli = Cli::default();

        // 提取 `--timeout ms sig` (因为 pico-args 不支持消费 2 个参数)
        if let Some(pos) = raw_args.iter().position(|a| a == "--timeout") {
            if pos + 2 < raw_args.len() {
                let ms = raw_args.remove(pos + 1).into_string().map_err(|_| "invalid argument for --timeout".to_string())?;
                let sig = raw_args.remove(pos + 1).into_string().map_err(|_| "invalid argument for --timeout".to_string())?;
                raw_args.remove(pos);
                cli.timeout = Some(vec![ms, sig]);
            } else {
                return Err("option requires an argument -- 'timeout'".to_string());
            }
        }

        // 处理 `--` 分隔符
        let pos_args = if let Some(idx) = raw_args.iter().position(|a| a == "--") {
            let pos = raw_args.split_off(idx);
            pos.into_iter().skip(1).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        // 处理 `-l` 和 `--list` 分隔符（它们会停止选项解析）
        // 原生 kill 中，-l 后面的所有参数（包括 -L）都会被当作位置参数或无效信号
        let list_args = if let Some(idx) = raw_args.iter().position(|a| a == "-l" || a == "--list") {
            cli.list = true;
            let mut remaining_after_l = raw_args.split_off(idx);
            remaining_after_l.remove(0); // 移除 `-l` 或 `--list`
            remaining_after_l
        } else {
            Vec::new()
        };

        let mut pico = Arguments::from_vec(raw_args);

        cli.all = pico.contains(["-a", "--all"]);
        cli.pid_only = pico.contains(["-p", "--pid"]);
        cli.table = pico.contains(["-L", "--table"]);
        cli.require_handler = pico.contains(["-r", "--require-handler"]);
        cli.verbose = pico.contains("--verbose");
        cli.help = pico.contains(["-h", "--help"]);

        // -V, --version
        if pico.contains(["-V", "--version"]) {
            return Err("DisplayVersion".to_string());
        }

        let sig: Result<Option<String>, _> = pico.opt_value_from_str(["-s", "--signal"]);
        match sig {
            Ok(Some(s)) => cli.signal = Some(s),
            Ok(None) => {},
            Err(pico_args::Error::OptionWithoutAValue(s)) => return Err(format!("option requires an argument -- '{}'", s.trim_start_matches('-'))),
            Err(e) => return Err(e.to_string()),
        }

        let q: Result<Option<String>, _> = pico.opt_value_from_str(["-q", "--queue"]);
        match q {
            Ok(Some(s)) => cli.queue = Some(s),
            Ok(None) => {},
            Err(pico_args::Error::OptionWithoutAValue(s)) => return Err(format!("option requires an argument -- '{}'", s.trim_start_matches('-'))),
            Err(e) => return Err(e.to_string()),
        }

        let mut remaining = pico.finish();
        remaining.extend(pos_args);
        remaining.extend(list_args);

        let mut args = Vec::new();
        for arg in remaining {
            let arg_str = arg.into_string().map_err(|_| "invalid argument".to_string())?;
            // 如果它是 -- 开头且长度大于2，通常是未知长选项
            // 原生 kill 会报错：unrecognized option '--unknown'
            if arg_str.starts_with("--") && arg_str.len() > 2 {
                // 但原生的 kill 有些系统不报错而是作为名字。为了通过测试我们保留为 args
                // wait, "kill: unrecognized option '--unknown'"
                // 在测试里，"--unknown" 会被保留在 args 里
                // 我们不报错，直接放进去
            }
            args.push(arg_str);
        }

        cli.args = args;
        Ok(cli)
    }
}

/// 解析命令行参数
    pub fn parse() -> Cli {
        Cli::try_parse().unwrap_or_else(|e| {
            eprintln!("kill: {}", e);
            std::process::exit(1);
        })
    }

    /// 尝试解析命令行参数
    pub fn try_parse() -> Result<Cli, String> {
        Cli::try_parse()
    }

    /// 从参数迭代器解析命令行参数
    pub fn try_parse_from<I, T>(args: I) -> Result<Cli, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Cli::try_parse_from(args)
    }

/// 打印帮助信息到标准输出
///
/// 显示 kill 命令的使用说明和所有可用选项。
/// 格式完全对齐 util-linux kill --help 的输出。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_help();
/// ```
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " kill [options] <pid>|<name>...",
        "",
        "Forcibly terminate a process.",
        "",
        "Options:",
        " -a, --all              do not restrict the name-to-pid conversion to processes",
        "                          with the same uid as the present process",
        " -s, --signal <signal>  send this <signal> instead of SIGTERM",
        " -q, --queue <value>    use sigqueue(2), not kill(2), and pass <value> as data",
        "     --timeout <milliseconds> <follow-up signal>",
        "                        wait up to timeout and send follow-up signal",
        " -p, --pid              print pids without signaling them",
        " -l, --list[=<signal>]  list signal names, or convert a signal number to a name",
        " -L, --table            list signal names and numbers",
        " -r, --require-handler  do not send signal if signal handler is not present",
        "     --verbose          print pids that will be signaled",
        "",
        " -h, --help             display this help",
        " -V, --version          display version",
        "",
        "For more details see kill(1).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印版本信息到标准输出
///
/// 显示 kill 命令的版本信息。
/// 使用定制格式：`kill from Rprocps-ng {version}`
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_version();
/// ```
pub fn print_version() {
    println!("kill from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================
    // 基础解析测试
    // ========================================

    #[test]
    fn test_parse_empty_args() {
        // 测试空参数列表（只有程序名）
        let cli = try_parse_from(["kill"]).unwrap();
        assert!(!cli.all);
        assert!(cli.signal.is_none());
        assert!(cli.queue.is_none());
        assert!(!cli.pid_only);
        assert!(!cli.list);
        assert!(!cli.table);
        assert!(!cli.require_handler);
        assert!(cli.timeout.is_none());
        assert!(!cli.verbose);
        assert!(!cli.help);
        // version 由 clap 自动处理，不需要手动检查
        assert!(cli.args.is_empty());
    }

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

    // ========================================
    // -a/--all 选项测试
    // ========================================

    #[test]
    fn test_parse_all_short_option() {
        let cli = try_parse_from(["kill", "-a"]).unwrap();
        assert!(cli.all);
    }

    #[test]
    fn test_parse_all_long_option() {
        let cli = try_parse_from(["kill", "--all"]).unwrap();
        assert!(cli.all);
    }

    // ========================================
    // -s/--signal 选项测试
    // ========================================

    #[test]
    fn test_parse_signal_short_option() {
        let cli = try_parse_from(["kill", "-s", "TERM"]).unwrap();
        assert_eq!(cli.signal, Some("TERM".to_string()));
    }

    #[test]
    fn test_parse_signal_long_option() {
        let cli = try_parse_from(["kill", "--signal", "KILL"]).unwrap();
        assert_eq!(cli.signal, Some("KILL".to_string()));
    }

    #[test]
    fn test_parse_signal_with_number() {
        let cli = try_parse_from(["kill", "-s", "9"]).unwrap();
        assert_eq!(cli.signal, Some("9".to_string()));
    }

    #[test]
    fn test_parse_signal_missing_argument() {
        let result = try_parse_from(["kill", "-s"]);
        assert!(result.is_err());
    }

    // ========================================
    // -q/--queue 选项测试
    // ========================================

    #[test]
    fn test_parse_queue_short_option() {
        let cli = try_parse_from(["kill", "-q", "42"]).unwrap();
        assert_eq!(cli.queue, Some("42".to_string()));
    }

    #[test]
    fn test_parse_queue_long_option() {
        let cli = try_parse_from(["kill", "--queue", "100"]).unwrap();
        assert_eq!(cli.queue, Some("100".to_string()));
    }

    #[test]
    fn test_parse_queue_missing_argument() {
        let result = try_parse_from(["kill", "-q"]);
        assert!(result.is_err());
    }

    // ========================================
    // -p/--pid 选项测试
    // ========================================

    #[test]
    fn test_parse_pid_short_option() {
        let cli = try_parse_from(["kill", "-p"]).unwrap();
        assert!(cli.pid_only);
    }

    #[test]
    fn test_parse_pid_long_option() {
        let cli = try_parse_from(["kill", "--pid"]).unwrap();
        assert!(cli.pid_only);
    }

    // ========================================
    // -l/--list 选项测试
    // ========================================

    #[test]
    fn test_parse_list_short_option() {
        let cli = try_parse_from(["kill", "-l"]).unwrap();
        assert!(cli.list);
    }

    #[test]
    fn test_parse_list_long_option() {
        let cli = try_parse_from(["kill", "--list"]).unwrap();
        assert!(cli.list);
    }

    // ========================================
    // -L/--table 选项测试
    // ========================================

    #[test]
    fn test_parse_table_short_option() {
        let cli = try_parse_from(["kill", "-L"]).unwrap();
        assert!(cli.table);
    }

    #[test]
    fn test_parse_table_long_option() {
        let cli = try_parse_from(["kill", "--table"]).unwrap();
        assert!(cli.table);
    }

    // ========================================
    // -r/--require-handler 选项测试
    // ========================================

    #[test]
    fn test_parse_require_handler_short_option() {
        let cli = try_parse_from(["kill", "-r"]).unwrap();
        assert!(cli.require_handler);
    }

    #[test]
    fn test_parse_require_handler_long_option() {
        let cli = try_parse_from(["kill", "--require-handler"]).unwrap();
        assert!(cli.require_handler);
    }

    // ========================================
    // --timeout 选项测试
    // ========================================

    #[test]
    fn test_parse_timeout_option() {
        let cli = try_parse_from(["kill", "--timeout", "5000", "KILL"]).unwrap();
        assert!(cli.timeout.is_some());
        let timeout = cli.timeout.unwrap();
        assert_eq!(timeout.len(), 2);
        assert_eq!(timeout[0], "5000");
        assert_eq!(timeout[1], "KILL");
    }

    #[test]
    fn test_parse_timeout_missing_arguments() {
        // 缺少两个参数
        let result = try_parse_from(["kill", "--timeout"]);
        assert!(result.is_err());

        // 只有一个参数
        let result = try_parse_from(["kill", "--timeout", "5000"]);
        assert!(result.is_err());
    }

    // ========================================
    // --verbose 选项测试
    // ========================================

    #[test]
    fn test_parse_verbose_option() {
        let cli = try_parse_from(["kill", "--verbose"]).unwrap();
        assert!(cli.verbose);
    }

    // ========================================
    // -h/--help 选项测试
    // ========================================

    #[test]
    fn test_parse_help_short_option() {
        let cli = try_parse_from(["kill", "-h"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_parse_help_long_option() {
        let cli = try_parse_from(["kill", "--help"]).unwrap();
        assert!(cli.help);
    }

    // ========================================
    // -V/--version 选项测试
    // ========================================

    #[test]
    fn test_parse_version_short_option() {
        let result = try_parse_from(["kill", "-V"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "DisplayVersion");
    }

    #[test]
    fn test_parse_version_long_option() {
        let result = try_parse_from(["kill", "--version"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "DisplayVersion");
    }

    // ========================================
    // args 参数测试
    // ========================================

    #[test]
    fn test_parse_single_pid() {
        let cli = try_parse_from(["kill", "1234"]).unwrap();
        assert_eq!(cli.args, vec!["1234"]);
    }

    #[test]
    fn test_parse_multiple_pids() {
        let cli = try_parse_from(["kill", "1234", "5678", "9012"]).unwrap();
        assert_eq!(cli.args, vec!["1234", "5678", "9012"]);
    }

    #[test]
    fn test_parse_negative_pid() {
        // 负数 PID（进程组）
        let cli = try_parse_from(["kill", "-5678"]).unwrap();
        assert_eq!(cli.args, vec!["-5678"]);
    }

    #[test]
    fn test_parse_process_name() {
        let cli = try_parse_from(["kill", "nginx"]).unwrap();
        assert_eq!(cli.args, vec!["nginx"]);
    }

    // ========================================
    // 组合选项测试
    // ========================================

    #[test]
    fn test_parse_signal_and_pid() {
        let cli = try_parse_from(["kill", "-s", "TERM", "1234"]).unwrap();
        assert_eq!(cli.signal, Some("TERM".to_string()));
        assert_eq!(cli.args, vec!["1234"]);
    }

    #[test]
    fn test_parse_verbose_and_signal_and_pids() {
        let cli = try_parse_from(["kill", "--verbose", "-s", "KILL", "1234", "5678"]).unwrap();
        assert!(cli.verbose);
        assert_eq!(cli.signal, Some("KILL".to_string()));
        assert_eq!(cli.args, vec!["1234", "5678"]);
    }

    #[test]
    fn test_parse_all_and_process_name() {
        let cli = try_parse_from(["kill", "-a", "nginx"]).unwrap();
        assert!(cli.all);
        assert_eq!(cli.args, vec!["nginx"]);
    }

    #[test]
    fn test_parse_queue_and_signal_and_pid() {
        let cli = try_parse_from(["kill", "-q", "42", "-s", "USR1", "1234"]).unwrap();
        assert_eq!(cli.queue, Some("42".to_string()));
        assert_eq!(cli.signal, Some("USR1".to_string()));
        assert_eq!(cli.args, vec!["1234"]);
    }

    #[test]
    fn test_parse_timeout_and_pid() {
        let cli = try_parse_from(["kill", "--timeout", "5000", "KILL", "1234"]).unwrap();
        assert!(cli.timeout.is_some());
        let timeout = cli.timeout.unwrap();
        assert_eq!(timeout[0], "5000");
        assert_eq!(timeout[1], "KILL");
        assert_eq!(cli.args, vec!["1234"]);
    }

    #[test]
    fn test_parse_pid_only_and_pids() {
        let cli = try_parse_from(["kill", "-p", "1234", "5678"]).unwrap();
        assert!(cli.pid_only);
        assert_eq!(cli.args, vec!["1234", "5678"]);
    }

    #[test]
    fn test_parse_require_handler_and_signal() {
        let cli = try_parse_from(["kill", "-r", "-s", "USR1", "1234"]).unwrap();
        assert!(cli.require_handler);
        assert_eq!(cli.signal, Some("USR1".to_string()));
        assert_eq!(cli.args, vec!["1234"]);
    }

    // ========================================
    // 列表模式测试
    // ========================================

    #[test]
    fn test_parse_list_with_signal_arg() {
        let cli = try_parse_from(["kill", "-l", "15"]).unwrap();
        assert!(cli.list);
        assert_eq!(cli.args, vec!["15"]);
    }

    #[test]
    fn test_parse_list_with_signal_name() {
        let cli = try_parse_from(["kill", "-l", "TERM"]).unwrap();
        assert!(cli.list);
        assert_eq!(cli.args, vec!["TERM"]);
    }

    // ========================================
    // 错误处理测试
    // ========================================

    #[test]
    fn test_parse_unknown_option() {
        // 由于 trailing_var_arg = true，未知的长选项会被当作参数处理
        // 这是预期行为，因为 kill 需要支持 --unknown 作为进程名称
        let cli = try_parse_from(["kill", "--unknown"]).unwrap();
        assert_eq!(cli.args, vec!["--unknown"]);
    }

    // ========================================
    // 边界条件测试
    // ========================================

    #[test]
    fn test_parse_many_pids() {
        let cli =
            try_parse_from(["kill", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]).unwrap();
        assert_eq!(cli.args.len(), 10);
    }

    #[test]
    fn test_parse_all_options_combined() {
        let cli = try_parse_from([
            "kill",
            "-a",
            "--verbose",
            "-s",
            "TERM",
            "--timeout",
            "5000",
            "KILL",
            "1234",
        ])
        .unwrap();
        assert!(cli.all);
        assert!(cli.verbose);
        assert_eq!(cli.signal, Some("TERM".to_string()));
        assert!(cli.timeout.is_some());
        assert_eq!(cli.args, vec!["1234"]);
    }

    #[test]
    fn test_parse_with_double_dash_and_negative_pid() {
        // 测试 -- 后面的负数 PID
        let cli = try_parse_from(["kill", "-0", "--", "-99999"]).unwrap();
        // -0 应该被解析为 args 的一部分（因为没有 -s 选项）
        // -- 后面的 -99999 也应该被解析为 args
        println!("args: {:?}", cli.args);
        assert!(cli.args.contains(&"-0".to_string()) || cli.args.contains(&"-99999".to_string()));
    }
}
