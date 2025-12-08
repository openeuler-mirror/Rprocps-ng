//! sysctl 命令行参数解析模块
//!
//! 本模块负责解析 sysctl 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-a, --all`: 显示所有内核参数
//! - `-A`: 与 -a 相同
//! - `-n, --values`: 仅显示参数值
//! - `-N, --names`: 仅显示参数名
//! - `-b, --binary`: 二进制输出（不添加换行符）
//! - `-e, --ignore`: 忽略未知键的错误
//! - `-q, --quiet`: 静默模式
//! - `-w, --write`: 写入参数值
//! - `-p, --load`: 从文件加载配置
//! - `--system`: 从系统目录加载配置
//! - `--dry-run`: 模拟运行
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 示例
//!
//! ```rust,no_run
//! use sysctl::cli;
//!
//! // 解析命令行参数
//! let cli = cli::Cli::parse_args();
//! ```

use clap::{ArgGroup, Parser};

/// sysctl 命令行参数结构
///
/// 使用 clap derive 宏定义命令行参数。
#[derive(Clone, Debug, Parser)]
#[command(
    name = "sysctl",
    about = "configure kernel parameters at runtime",
    disable_help_flag = true,
    disable_version_flag = true
)]
#[command(group(ArgGroup::new("output_format").multiple(false)))]
pub struct Cli {
    /// 显示所有内核参数
    ///
    /// 对应 `-a, --all` 选项
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// 显示所有内核参数（与 -a 相同）
    ///
    /// 对应 `-A` 选项
    #[arg(short = 'A', hide = true)]
    pub all_alias: bool,

    /// 仅显示参数值
    ///
    /// 对应 `-n, --values` 选项
    #[arg(short = 'n', long = "values", group = "output_format")]
    pub values: bool,

    /// 仅显示参数名
    ///
    /// 对应 `-N, --names` 选项
    #[arg(short = 'N', long = "names", group = "output_format")]
    pub names: bool,

    /// 二进制输出（不添加换行符）
    ///
    /// 对应 `-b, --binary` 选项
    #[arg(short = 'b', long = "binary", group = "output_format")]
    pub binary: bool,

    /// 写入参数值
    ///
    /// 对应 `-w, --write` 选项
    #[arg(short = 'w', long = "write")]
    pub write: bool,

    /// 从文件加载配置
    ///
    /// 对应 `-p, --load` 选项
    /// 如果不指定文件路径，默认使用 /etc/sysctl.conf
    #[arg(short = 'p', long = "load", num_args = 0..=1, default_missing_value = "")]
    pub load: Option<String>,

    /// 从系统目录加载所有配置
    ///
    /// 对应 `--system` 选项
    #[arg(long = "system")]
    pub system: bool,

    /// 忽略未知键的错误
    ///
    /// 对应 `-e, --ignore` 选项
    #[arg(short = 'e', long = "ignore")]
    pub ignore: bool,

    /// 静默模式
    ///
    /// 对应 `-q, --quiet` 选项
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// 模拟运行
    ///
    /// 对应 `--dry-run` 选项
    #[arg(long = "dry-run")]
    pub dry_run: bool,

    /// 显示帮助信息
    ///
    /// 对应 `-h, --help` 选项
    #[arg(long = "help")]
    pub help: bool,

    /// 显示版本信息
    ///
    /// 对应 `-V, --version` 选项
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 参数列表
    ///
    /// 可以是参数名（用于读取）或 name=value 格式（用于写入）
    #[arg(trailing_var_arg = true)]
    pub params: Vec<String>,
}

impl Cli {
    /// 解析命令行参数
    ///
    /// 从 `std::env::args()` 读取参数并解析。
    ///
    /// # 返回值
    ///
    /// 返回解析后的 `Cli` 结构
    pub fn parse_args() -> Self {
        Self::parse()
    }

    /// 从参数迭代器解析
    ///
    /// # 参数
    ///
    /// * `args` - 参数迭代器
    ///
    /// # 返回值
    ///
    /// 返回解析后的 `Cli` 结构
    pub fn parse_from_args<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::parse_from(args)
    }

    /// 尝试从参数迭代器解析
    ///
    /// # 参数
    ///
    /// * `args` - 参数迭代器
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(Cli)`，失败返回 `Err(clap::Error)`
    pub fn try_parse_from_args<I, T>(args: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::try_parse_from(args)
    }

    /// 检查是否请求显示所有参数
    ///
    /// 当 `-a` 或 `-A` 选项被指定时返回 true
    pub fn is_display_all(&self) -> bool {
        self.all || self.all_alias
    }
}

/// 打印帮助信息
///
/// 输出与上游 procps-ng sysctl 一致的帮助信息格式。
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " sysctl [options] [variable[=value] ...]",
        " sysctl [options] -p [file or regexp] ...",
        "",
        "Options:",
        "  -a, --all            display all variables",
        "  -A                   alias of -a",
        "  -X                   alias of -a",
        "      --deprecated     include deprecated parameters to listing",
        "  -b, --binary         print value without new line",
        "  -e, --ignore         ignore unknown variables errors",
        "  -N, --names          print variable names without values",
        "  -n, --values         print only values of the given variable(s)",
        "  -p, --load[=<file>]  read values from file",
        "  -f                   alias of -p",
        "      --system         read values from all system directories",
        "  -r, --pattern <expression>",
        "                       select setting that match expression",
        "  -q, --quiet          do not echo variable set",
        "  -w, --write          enable writing a value to variable",
        "  -o                   does nothing",
        "  -x                   does nothing",
        "  -d                   alias of -h",
        "",
        "  -h, --help           display this help and exit",
        "  -V, --version        output version information and exit",
        "",
        "For more details see sysctl(8).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印版本信息
///
/// 输出版本信息，使用 Cargo 包版本。
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== Cli 解析测试 ====================

    #[test]
    fn test_cli_default() {
        let cli = Cli::try_parse_from_args(["sysctl"]).unwrap();
        assert!(!cli.all);
        assert!(!cli.all_alias);
        assert!(!cli.values);
        assert!(!cli.names);
        assert!(!cli.binary);
        assert!(!cli.write);
        assert!(cli.load.is_none());
        assert!(!cli.system);
        assert!(!cli.ignore);
        assert!(!cli.quiet);
        assert!(!cli.dry_run);
        assert!(!cli.help);
        assert!(!cli.version);
        assert!(cli.params.is_empty());
    }

    #[test]
    fn test_cli_all_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(cli.all);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_all_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--all"]).unwrap();
        assert!(cli.all);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_all_alias() {
        let cli = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        assert!(cli.all_alias);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_values_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-n", "kernel.hostname"]).unwrap();
        assert!(cli.values);
        assert!(!cli.names);
    }

    #[test]
    fn test_cli_values_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--values", "kernel.hostname"]).unwrap();
        assert!(cli.values);
    }

    #[test]
    fn test_cli_names_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-N", "kernel.hostname"]).unwrap();
        assert!(cli.names);
        assert!(!cli.values);
    }

    #[test]
    fn test_cli_names_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--names", "kernel.hostname"]).unwrap();
        assert!(cli.names);
    }

    #[test]
    fn test_cli_binary_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-b", "kernel.hostname"]).unwrap();
        assert!(cli.binary);
    }

    #[test]
    fn test_cli_binary_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--binary", "kernel.hostname"]).unwrap();
        assert!(cli.binary);
    }

    #[test]
    fn test_cli_output_format_mutual_exclusion() {
        // -n 和 -N 不能同时使用
        let result = Cli::try_parse_from_args(["sysctl", "-n", "-N", "kernel.hostname"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_output_format_mutual_exclusion_binary() {
        // -n 和 -b 不能同时使用
        let result = Cli::try_parse_from_args(["sysctl", "-n", "-b", "kernel.hostname"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_write_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.write);
    }

    #[test]
    fn test_cli_write_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--write", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.write);
    }

    #[test]
    fn test_cli_load_short_no_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
        assert!(cli.load.is_some());
        assert_eq!(cli.load.as_deref(), Some(""));
    }

    #[test]
    fn test_cli_load_short_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "/etc/sysctl.conf"]).unwrap();
        assert!(cli.load.is_some());
        assert_eq!(cli.load.as_deref(), Some("/etc/sysctl.conf"));
    }

    #[test]
    fn test_cli_load_long_no_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load"]).unwrap();
        assert!(cli.load.is_some());
        assert_eq!(cli.load.as_deref(), Some(""));
    }

    #[test]
    fn test_cli_load_long_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load=/etc/sysctl.conf"]).unwrap();
        assert!(cli.load.is_some());
        assert_eq!(cli.load.as_deref(), Some("/etc/sysctl.conf"));
    }

    #[test]
    fn test_cli_system() {
        let cli = Cli::try_parse_from_args(["sysctl", "--system"]).unwrap();
        assert!(cli.system);
    }

    #[test]
    fn test_cli_ignore_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-e", "kernel.hostname"]).unwrap();
        assert!(cli.ignore);
    }

    #[test]
    fn test_cli_ignore_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--ignore", "kernel.hostname"]).unwrap();
        assert!(cli.ignore);
    }

    #[test]
    fn test_cli_quiet_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-q", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_quiet_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--quiet", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_dry_run() {
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.dry_run);
    }

    #[test]
    fn test_cli_help() {
        let cli = Cli::try_parse_from_args(["sysctl", "--help"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_cli_version_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-V"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_cli_version_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--version"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_cli_params_single() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname"]);
    }

    #[test]
    fn test_cli_params_multiple() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname", "kernel.ostype"]);
    }

    #[test]
    fn test_cli_params_with_value() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname=myhost"]);
    }

    #[test]
    fn test_cli_combined_options() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "-n"]).unwrap();
        assert!(cli.all);
        assert!(cli.values);
    }

    #[test]
    fn test_cli_all_with_ignore() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "-e"]).unwrap();
        assert!(cli.all);
        assert!(cli.ignore);
    }

    // ==================== 帮助和版本测试 ====================

    #[test]
    fn test_print_help_no_panic() {
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        print_version();
    }

    // ==================== is_display_all 测试 ====================

    #[test]
    fn test_is_display_all_false() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        assert!(!cli.is_display_all());
    }

    #[test]
    fn test_is_display_all_with_a() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_is_display_all_with_big_a() {
        let cli = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        assert!(cli.is_display_all());
    }
}
