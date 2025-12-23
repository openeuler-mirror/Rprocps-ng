//! 命令行参数解析模块
//!
//! 使用 clap derive 宏实现参数解析，完全对齐 procps-ng 4.0.5 的 pidof 行为。
//!
//! # 支持的选项
//!
//! - `-s, --single-shot`: 仅返回一个 PID
//! - `-c, --check-root`: 仅返回相同根目录的进程
//! - `-q`: 静默模式，仅设置退出码
//! - `-w, --with-workers`: 包含内核工作线程
//! - `-x`: 同时匹配脚本
//! - `-o, --omit-pid <PID,...>`: 排除指定 PID
//! - `-t, --lightweight`: 包含线程
//! - `-S, --separator <SEP>`: 自定义分隔符
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 示例
//!
//! ```no_run
//! use pidof::cli;
//!
//! // 解析命令行参数
//! let cli = cli::parse();
//!
//! // 检查帮助选项
//! if cli.help {
//!     cli::print_help();
//! }
//! ```

use std::collections::HashSet;

use clap::Parser;

use crate::types::Config;

/// pidof - 查找正在运行的程序的进程 ID
#[derive(Parser, Debug, Clone, Default)]
#[command(
    name = "pidof",
    version,
    about = "find the process ID of a running program",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 仅返回一个 PID
    #[arg(short = 's', long = "single-shot")]
    pub single_shot: bool,

    /// 仅返回相同根目录的进程
    #[arg(short = 'c', long = "check-root")]
    pub check_root: bool,

    /// 静默模式，仅设置退出码
    #[arg(short = 'q')]
    pub quiet: bool,

    /// 包含内核工作线程
    #[arg(short = 'w', long = "with-workers")]
    pub with_workers: bool,

    /// 同时匹配脚本
    #[arg(short = 'x')]
    pub scripts: bool,

    /// 排除指定 PID（支持逗号分隔）
    #[arg(short = 'o', long = "omit-pid", value_name = "PID,...")]
    pub omit_pid: Vec<String>,

    /// 包含线程
    #[arg(short = 't', long = "lightweight")]
    pub lightweight: bool,

    /// 自定义分隔符
    #[arg(short = 'S', long = "separator", value_name = "SEP")]
    pub separator: Option<String>,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 要查找的程序名
    #[arg(value_name = "program")]
    pub programs: Vec<String>,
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

    /// 尝试解析命令行参数，返回 Result
    ///
    /// # 返回值
    ///
    /// 成功时返回 Cli 结构体，失败时返回 clap::Error
    pub fn try_parse_args() -> Result<Self, clap::Error> {
        Self::try_parse()
    }

    /// 将 Cli 转换为 Config
    ///
    /// 解析 omit_pid 参数并构建 Config 结构体。
    ///
    /// # 返回值
    ///
    /// 转换后的 Config 结构体
    pub fn to_config(&self) -> Config {
        let omit_pids = parse_omit_pids(&self.omit_pid);
        let separator = self.separator.clone().unwrap_or_else(|| " ".to_string());

        Config {
            programs: self.programs.clone(),
            single_shot: self.single_shot,
            check_root: self.check_root,
            quiet: self.quiet,
            with_workers: self.with_workers,
            scripts: self.scripts,
            omit_pids,
            lightweight: self.lightweight,
            separator,
            help: self.help,
            version: self.version,
        }
    }
}

/// 解析命令行参数
///
/// 这是模块级别的便捷函数，等同于 `Cli::parse_args()`。
///
/// # 返回值
///
/// 解析后的 Cli 结构体
///
/// # 示例
///
/// ```no_run
/// use pidof::cli;
///
/// let cli = cli::parse();
/// println!("Programs: {:?}", cli.programs);
/// ```
pub fn parse() -> Cli {
    Cli::parse_args()
}

/// 尝试解析命令行参数
///
/// 与 `parse()` 不同，此函数在解析失败时返回错误而不是退出程序。
///
/// # 返回值
///
/// 成功时返回 Cli 结构体，失败时返回 clap::Error
pub fn try_parse() -> Result<Cli, clap::Error> {
    Cli::try_parse_args()
}

/// 打印帮助信息到标准输出
///
/// 格式完全对齐 procps-ng pidof 的输出
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " pidof [options] [program [...]]",
        "",
        "Options:",
        " -s, --single-shot         return one PID only",
        " -c, --check-root          omit processes with different root",
        " -q,                       quiet mode, only set the exit code",
        " -w, --with-workers        show kernel workers too",
        " -x                        also find shells running the named scripts",
        " -o, --omit-pid <PID,...>  omit processes with PID",
        " -t, --lightweight         list threads too",
        " -S, --separator SEP       use SEP as separator put between PIDs",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see pidof(1).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印帮助信息到标准错误
///
/// 用于错误处理时输出帮助信息
pub fn print_help_to_stderr() {
    let lines = [
        "",
        "Usage:",
        " pidof [options] [program [...]]",
        "",
        "Options:",
        " -s, --single-shot         return one PID only",
        " -c, --check-root          omit processes with different root",
        " -q,                       quiet mode, only set the exit code",
        " -w, --with-workers        show kernel workers too",
        " -x                        also find shells running the named scripts",
        " -o, --omit-pid <PID,...>  omit processes with PID",
        " -t, --lightweight         list threads too",
        " -S, --separator SEP       use SEP as separator put between PIDs",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see pidof(1).",
    ];
    for line in lines {
        eprintln!("{line}");
    }
}

/// 打印使用说明到标准错误
///
/// 用于参数错误时输出简短的使用说明
pub fn print_usage_stderr() {
    eprintln!("Usage: pidof [options] program [program...]");
}

/// 打印版本信息到标准输出
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

/// 解析要忽略的 PID 列表
///
/// 支持以下格式：
/// - 单个 PID: "123"
/// - 逗号分隔的多个 PID: "123,456,789"
/// - 特殊值 %PPID: 表示父进程 PID
///
/// # 参数
///
/// - `omit_args`: 要解析的 PID 字符串列表
///
/// # 返回值
///
/// 解析后的 PID 集合
fn parse_omit_pids(omit_args: &[String]) -> HashSet<i32> {
    let mut pids = HashSet::new();
    for arg in omit_args {
        for part in arg.split(',') {
            let part = part.trim();
            if part == "%PPID" {
                // 获取父进程 PID
                #[cfg(unix)]
                {
                    use std::os::unix::process::parent_id;
                    pids.insert(parent_id() as i32);
                }
                #[cfg(not(unix))]
                {
                    // 非 Unix 系统上忽略 %PPID
                    eprintln!("pidof: warning: %PPID not supported on this platform");
                }
            } else if let Ok(pid) = part.parse::<i32>() {
                pids.insert(pid);
            }
            // 无效的 PID 字符串会被静默忽略
        }
    }
    pids
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, clap::Error> {
        let mut full_args = vec!["pidof"];
        full_args.extend(args);
        Cli::try_parse_from(full_args)
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_cli_default_values() {
        let cli = Cli::default();
        assert!(!cli.single_shot);
        assert!(!cli.check_root);
        assert!(!cli.quiet);
        assert!(!cli.with_workers);
        assert!(!cli.scripts);
        assert!(cli.omit_pid.is_empty());
        assert!(!cli.lightweight);
        assert!(cli.separator.is_none());
        assert!(!cli.help);
        assert!(!cli.version);
        assert!(cli.programs.is_empty());
    }

    // ==================== -s/--single-shot 选项测试 ====================

    #[test]
    fn test_single_shot_short() {
        let cli = parse_args(&["-s", "bash"]).unwrap();
        assert!(cli.single_shot);
    }

    #[test]
    fn test_single_shot_long() {
        let cli = parse_args(&["--single-shot", "bash"]).unwrap();
        assert!(cli.single_shot);
    }

    // ==================== -c/--check-root 选项测试 ====================

    #[test]
    fn test_check_root_short() {
        let cli = parse_args(&["-c", "bash"]).unwrap();
        assert!(cli.check_root);
    }

    #[test]
    fn test_check_root_long() {
        let cli = parse_args(&["--check-root", "bash"]).unwrap();
        assert!(cli.check_root);
    }

    // ==================== -q 选项测试 ====================

    #[test]
    fn test_quiet_short() {
        let cli = parse_args(&["-q", "bash"]).unwrap();
        assert!(cli.quiet);
    }

    // ==================== -w/--with-workers 选项测试 ====================

    #[test]
    fn test_with_workers_short() {
        let cli = parse_args(&["-w", "bash"]).unwrap();
        assert!(cli.with_workers);
    }

    #[test]
    fn test_with_workers_long() {
        let cli = parse_args(&["--with-workers", "bash"]).unwrap();
        assert!(cli.with_workers);
    }

    // ==================== -x 选项测试 ====================

    #[test]
    fn test_scripts_short() {
        let cli = parse_args(&["-x", "test.sh"]).unwrap();
        assert!(cli.scripts);
    }

    // ==================== -o/--omit-pid 选项测试 ====================

    #[test]
    fn test_omit_pid_short() {
        let cli = parse_args(&["-o", "123", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["123"]);
    }

    #[test]
    fn test_omit_pid_long() {
        let cli = parse_args(&["--omit-pid", "123", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["123"]);
    }

    #[test]
    fn test_omit_pid_comma_separated() {
        let cli = parse_args(&["-o", "123,456,789", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["123,456,789"]);
    }

    #[test]
    fn test_omit_pid_multiple() {
        let cli = parse_args(&["-o", "123", "-o", "456", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["123", "456"]);
    }

    #[test]
    fn test_omit_pid_ppid() {
        let cli = parse_args(&["-o", "%PPID", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["%PPID"]);
    }

    // ==================== -t/--lightweight 选项测试 ====================

    #[test]
    fn test_lightweight_short() {
        let cli = parse_args(&["-t", "bash"]).unwrap();
        assert!(cli.lightweight);
    }

    #[test]
    fn test_lightweight_long() {
        let cli = parse_args(&["--lightweight", "bash"]).unwrap();
        assert!(cli.lightweight);
    }

    // ==================== -S/--separator 选项测试 ====================

    #[test]
    fn test_separator_short() {
        let cli = parse_args(&["-S", ",", "bash"]).unwrap();
        assert_eq!(cli.separator, Some(",".to_string()));
    }

    #[test]
    fn test_separator_long() {
        let cli = parse_args(&["--separator", "|", "bash"]).unwrap();
        assert_eq!(cli.separator, Some("|".to_string()));
    }

    #[test]
    fn test_separator_newline() {
        let cli = parse_args(&["-S", "\n", "bash"]).unwrap();
        assert_eq!(cli.separator, Some("\n".to_string()));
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

    // ==================== 程序名参数测试 ====================

    #[test]
    fn test_single_program() {
        let cli = parse_args(&["bash"]).unwrap();
        assert_eq!(cli.programs, vec!["bash"]);
    }

    #[test]
    fn test_multiple_programs() {
        let cli = parse_args(&["bash", "zsh", "fish"]).unwrap();
        assert_eq!(cli.programs, vec!["bash", "zsh", "fish"]);
    }

    #[test]
    fn test_no_programs() {
        let cli = parse_args(&[]).unwrap();
        assert!(cli.programs.is_empty());
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_single_shot_with_quiet() {
        let cli = parse_args(&["-s", "-q", "bash"]).unwrap();
        assert!(cli.single_shot);
        assert!(cli.quiet);
    }

    #[test]
    fn test_all_boolean_options() {
        let cli = parse_args(&["-s", "-c", "-q", "-w", "-x", "-t", "bash"]).unwrap();
        assert!(cli.single_shot);
        assert!(cli.check_root);
        assert!(cli.quiet);
        assert!(cli.with_workers);
        assert!(cli.scripts);
        assert!(cli.lightweight);
    }

    #[test]
    fn test_options_with_values() {
        let cli = parse_args(&["-o", "123", "-S", ",", "bash"]).unwrap();
        assert_eq!(cli.omit_pid, vec!["123"]);
        assert_eq!(cli.separator, Some(",".to_string()));
        assert_eq!(cli.programs, vec!["bash"]);
    }

    #[test]
    fn test_long_options_combined() {
        let cli = parse_args(&[
            "--single-shot",
            "--check-root",
            "--with-workers",
            "--lightweight",
            "--omit-pid",
            "123",
            "--separator",
            ",",
            "bash",
        ])
        .unwrap();
        assert!(cli.single_shot);
        assert!(cli.check_root);
        assert!(cli.with_workers);
        assert!(cli.lightweight);
        assert_eq!(cli.omit_pid, vec!["123"]);
        assert_eq!(cli.separator, Some(",".to_string()));
        assert_eq!(cli.programs, vec!["bash"]);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_unknown_short_option() {
        let result = parse_args(&["-z", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_long_option() {
        let result = parse_args(&["--unknown", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_omit_pid_value() {
        let result = parse_args(&["-o"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_separator_value() {
        let result = parse_args(&["-S"]);
        assert!(result.is_err());
    }

    // ==================== 辅助函数测试 ====================

    #[test]
    fn test_print_help_no_panic() {
        // 确保 print_help 不会 panic
        print_help();
    }

    #[test]
    fn test_print_help_to_stderr_no_panic() {
        // 确保 print_help_to_stderr 不会 panic
        print_help_to_stderr();
    }

    #[test]
    fn test_print_usage_stderr_no_panic() {
        // 确保 print_usage_stderr 不会 panic
        print_usage_stderr();
    }

    #[test]
    fn test_print_version_no_panic() {
        // 确保 print_version 不会 panic
        print_version();
    }

    #[test]
    fn test_parse_function() {
        // 测试模块级 parse 函数存在且可调用
        let _ = Cli::parse_args;
    }

    #[test]
    fn test_try_parse_function() {
        // 测试 try_parse 函数
        let _ = Cli::try_parse_args;
    }
}
