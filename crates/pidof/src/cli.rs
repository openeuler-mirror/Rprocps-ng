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

use std::ffi::OsString;
use pico_args::Arguments;

/// pidof - 查找正在运行的程序的进程 ID
#[derive(Debug, Clone, Default)]
pub struct Cli {
    pub single_shot: bool,
    pub check_root: bool,
    pub quiet: bool,
    pub with_workers: bool,
    pub scripts: bool,
    pub omit_pid: Vec<String>,
    pub lightweight: bool,
    pub separator: Option<String>,
    pub help: bool,
    pub version: bool,
    pub programs: Vec<String>,
}

impl Cli {
    pub fn parse_args() -> Self {
        parse()
    }

    pub fn try_parse() -> Result<Self, String> {
        Self::try_parse_from(std::env::args_os())
    }

    pub fn try_parse_from<I, T>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut iter = iter.into_iter();
        let _program_name = iter.next();

        let mut raw_args: Vec<OsString> = iter.map(Into::into).collect();
        let mut cli = Cli::default();

        let pos_args = if let Some(idx) = raw_args.iter().position(|a| a == "--") {
            let pos = raw_args.split_off(idx);
            pos.into_iter().skip(1).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        let mut pico = Arguments::from_vec(raw_args);

        cli.single_shot = pico.contains(["-s", "--single-shot"]);
        cli.check_root = pico.contains(["-c", "--check-root"]);
        cli.quiet = pico.contains("-q");
        cli.with_workers = pico.contains(["-w", "--with-workers"]);
        cli.scripts = pico.contains("-x");
        cli.lightweight = pico.contains(["-t", "--lightweight"]);
        cli.help = pico.contains(["-h", "--help"]);
        cli.version = pico.contains(["-V", "--version"]);

        macro_rules! extract_opt {
            ($pico:ident, $keys:expr) => {
                match $pico.opt_value_from_str($keys) {
                    Ok(val) => val,
                    Err(pico_args::Error::OptionWithoutAValue(opt)) => return Err(format!("option requires an argument -- '{}'", opt.trim_start_matches('-'))),
                    Err(e) => return Err(e.to_string()),
                }
            }
        }

        cli.separator = extract_opt!(pico, ["-S", "--separator"]);

        // Handle multiple -o options
        while let Some(pid) = extract_opt!(pico, ["-o", "--omit-pid"]) {
            cli.omit_pid.push(pid);
        }

        let mut remaining = pico.finish();
        remaining.extend(pos_args);

        let mut programs = Vec::new();
        for arg in remaining {
            let arg_str = arg.into_string().map_err(|_| "invalid argument".to_string())?;
            if arg_str.starts_with("--") && arg_str.len() > 2 {
                return Err(format!("unrecognized option '{}'", arg_str));
            } else if arg_str.starts_with("-") && arg_str.len() == 2 {
                return Err(format!("invalid option -- '{}'", arg_str.chars().nth(1).unwrap()));
            }
            programs.push(arg_str);
        }

        cli.programs = programs;
        Ok(cli)
    }

    pub fn try_parse_args() -> Result<Self, String> {
        Self::try_parse()
    }
}

pub fn parse() -> Cli {
    Cli::try_parse().unwrap_or_else(|e| {
        eprintln!("pidof: {}", e);
        std::process::exit(1);
    })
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

/// 打印版本信息
pub fn print_version() {
    println!("pidof from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, String> {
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
