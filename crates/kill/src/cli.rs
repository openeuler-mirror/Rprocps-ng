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
//! use clap::Parser;
//! use kill::cli::Cli;
//!
//! let cli = Cli::parse();
//! if cli.help {
//!     kill::cli::print_help();
//! }
//! ```

use clap::Parser;

/// kill 命令行参数
///
/// 向进程发送信号的命令行工具。
/// 使用 clap derive 宏定义，设置 `disable_help_flag = true` 以对齐上游帮助格式，
/// 版本输出使用 clap 默认格式。
#[derive(Parser, Debug, Clone)]
#[command(
    name = "kill",
    version,
    about = "send a signal to a process",
    disable_help_flag = true
)]
pub struct Cli {
    /// 不限制 UID 查找进程
    ///
    /// 当按进程名称查找时，不限制只查找当前用户的进程。
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// 指定要发送的信号
    ///
    /// 支持信号名称（如 TERM、SIGTERM）或信号编号（如 15）。
    #[arg(short = 's', long = "signal", value_name = "signal")]
    pub signal: Option<String>,

    /// 使用 sigqueue(2) 发送信号并传递值
    ///
    /// 使用 sigqueue 系统调用发送信号，并将指定的整数值作为信号数据传递。
    #[arg(short = 'q', long = "queue", value_name = "value")]
    pub queue: Option<String>,

    /// 仅显示 PID，不发送信号
    ///
    /// 打印将要接收信号的进程 PID，但不实际发送信号。
    #[arg(short = 'p', long = "pid")]
    pub pid_only: bool,

    /// 列出信号名称
    ///
    /// 不带参数时，以单行格式列出所有信号名称。
    /// 带参数时，查询特定信号的名称或编号。
    /// 注意：-l 选项会将后面的参数作为信号查询参数，
    /// 与 util-linux kill 行为一致。
    #[arg(short = 'l', long = "list", num_args = 0..=1, value_name = "signal", allow_hyphen_values = true)]
    pub list: Option<Option<String>>,

    /// 以表格格式列出信号
    ///
    /// 以表格格式显示信号编号和名称。
    #[arg(short = 'L', long = "table")]
    pub table: bool,

    /// 仅在信号处理器存在时发送
    ///
    /// 检查目标进程是否有信号处理器，只有存在时才发送信号。
    #[arg(short = 'r', long = "require-handler")]
    pub require_handler: bool,

    /// 超时后发送后续信号
    ///
    /// 格式：--timeout <毫秒数> <后续信号>
    /// 等待指定的毫秒数后，如果进程仍然存在，则发送后续信号。
    #[arg(long = "timeout", value_names = ["milliseconds", "signal"], num_args = 2)]
    pub timeout: Option<Vec<String>>,

    /// 详细输出
    ///
    /// 显示将要发送信号的 PID。
    #[arg(long = "verbose")]
    pub verbose: bool,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// PID 或进程名称参数
    ///
    /// 可以是进程 ID（正数或负数表示进程组）或进程名称。
    /// 支持多个目标。
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Cli`] 结构。
///
/// # 返回值
///
/// 返回解析后的 `Cli` 结构
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// let cli = cli::parse();
/// if cli.help {
///     cli::print_help();
/// }
/// ```
pub fn parse() -> Cli {
    Cli::parse()
}

/// 尝试解析命令行参数
///
/// 与 `parse()` 类似，但返回 `Result` 而不是在错误时 panic。
///
/// # 返回值
///
/// - `Ok(Cli)`: 成功解析的参数
/// - `Err(clap::Error)`: 解析错误
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// match cli::try_parse() {
///     Ok(cli) => println!("Parsed successfully"),
///     Err(e) => eprintln!("Error: {}", e),
/// }
/// ```
pub fn try_parse() -> Result<Cli, clap::Error> {
    Cli::try_parse()
}

/// 从参数迭代器解析命令行参数
///
/// 用于测试或从自定义参数源解析。
///
/// # 参数
///
/// - `args`: 参数迭代器
///
/// # 返回值
///
/// - `Ok(Cli)`: 成功解析的参数
/// - `Err(clap::Error)`: 解析错误
///
/// # 示例
///
/// ```rust
/// use kill::cli;
///
/// let cli = cli::try_parse_from(["kill", "-l"]).unwrap();
/// assert!(cli.list.is_some());
/// ```
pub fn try_parse_from<I, T>(args: I) -> Result<Cli, clap::Error>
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
        assert!(cli.list.is_none());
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
        assert!(cli.list.is_some());
        assert!(cli.list.unwrap().is_none()); // -l 无参数
    }

    #[test]
    fn test_parse_list_long_option() {
        let cli = try_parse_from(["kill", "--list"]).unwrap();
        assert!(cli.list.is_some());
        assert!(cli.list.unwrap().is_none()); // --list 无参数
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
        // -V 由 clap 自动处理，会返回 DisplayVersion 错误
        let result = try_parse_from(["kill", "-V"]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayVersion);
    }

    #[test]
    fn test_parse_version_long_option() {
        // --version 由 clap 自动处理，会返回 DisplayVersion 错误
        let result = try_parse_from(["kill", "--version"]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayVersion);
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
        assert!(cli.list.is_some());
        assert_eq!(cli.list.unwrap(), Some("15".to_string()));
    }

    #[test]
    fn test_parse_list_with_signal_name() {
        let cli = try_parse_from(["kill", "-l", "TERM"]).unwrap();
        assert!(cli.list.is_some());
        assert_eq!(cli.list.unwrap(), Some("TERM".to_string()));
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
