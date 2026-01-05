//! 命令行参数解析模块
//!
//! 本模块负责解析 pmap 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-x, --extended`: 显示扩展格式
//! - `-X`: 显示详细格式
//! - `-XX`: 显示内核提供的所有信息
//! - `-d, --device`: 显示设备格式
//! - `-q, --quiet`: 安静模式
//! - `-p, --show-path`: 显示完整路径
//! - `-A, --range=<low>[,<high>]`: 地址范围过滤
//! - `-c, --read-rc`: 读取默认 RC 文件
//! - `-C, --read-rc-from=<file>`: 从指定文件读取 RC
//! - `-n, --create-rc`: 创建默认 RC 文件
//! - `-N, --create-rc-to=<file>`: 创建 RC 文件到指定路径
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息

use clap::Parser;

/// 报告进程的内存映射
///
/// pmap 命令用于显示进程的内存映射信息，支持多种输出格式。
#[derive(Parser, Debug, Clone)]
#[command(
    name = "pmap",
    version,
    about = "report memory map of a process",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 显示扩展格式 (-x)
    #[arg(short = 'x', long = "extended")]
    pub extended: bool,

    /// 显示详细格式 (-X)
    ///
    /// WARNING: format changes according to /proc/PID/smaps
    #[arg(short = 'X')]
    pub detailed: bool,

    /// 显示内核提供的所有信息 (-XX)
    ///
    /// 此选项通过预处理转换为 --everything
    #[arg(long = "everything", hide = true)]
    pub everything: bool,

    /// 显示设备格式 (-d)
    #[arg(short = 'd', long = "device")]
    pub device: bool,

    /// 安静模式，不显示头部和尾部 (-q)
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// 显示完整路径 (-p)
    #[arg(short = 'p', long = "show-path")]
    pub show_path: bool,

    /// 地址范围过滤 (-A)
    ///
    /// 格式: <low>[,<high>]
    /// 地址可以是十进制或十六进制（0x 前缀）
    #[arg(short = 'A', long = "range", value_name = "low[,high]")]
    pub range: Option<String>,

    /// 读取默认 RC 文件 (-c)
    #[arg(short = 'c', long = "read-rc")]
    pub read_rc: bool,

    /// 从指定文件读取 RC (-C)
    #[arg(short = 'C', long = "read-rc-from", value_name = "file")]
    pub read_rc_from: Option<String>,

    /// 创建默认 RC 文件 (-n)
    #[arg(short = 'n', long = "create-rc")]
    pub create_rc: bool,

    /// 创建 RC 文件到指定路径 (-N)
    #[arg(short = 'N', long = "create-rc-to", value_name = "file")]
    pub create_rc_to: Option<String>,

    /// 显示帮助信息 (-h)
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息 (-V)
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 进程 ID 列表
    #[arg(value_name = "PID")]
    pub pids: Vec<i32>,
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

    /// 尝试解析命令行参数
    ///
    /// # 返回值
    ///
    /// 成功返回 Cli 结构体，失败返回 clap::Error
    pub fn try_parse_args() -> Result<Self, clap::Error> {
        Self::try_parse()
    }
}

/// 解析命令行参数
///
/// 这是模块级别的便捷函数，等同于 `Cli::parse_args()`。
///
/// # 注意
///
/// 此函数会处理 -XX 特殊选项。由于 clap 不直接支持 -XX 这种格式，
/// 我们需要在解析前预处理命令行参数。
pub fn parse() -> Cli {
    parse_from(std::env::args())
}

/// 尝试解析命令行参数
///
/// 这是模块级别的便捷函数，等同于 `Cli::try_parse_args()`。
///
/// # 返回值
///
/// 成功返回 Cli 结构体，失败返回 clap::Error
pub fn try_parse() -> Result<Cli, clap::Error> {
    try_parse_from(std::env::args())
}

/// 从迭代器解析命令行参数
///
/// 此函数处理 -XX 特殊选项的预处理。
pub fn parse_from<I, T>(args: I) -> Cli
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|s| s.into().to_string_lossy().into_owned())
        .collect();

    // 预处理 -XX 选项
    let processed_args = preprocess_args(&args);
    Cli::parse_from(processed_args)
}

/// 尝试从迭代器解析命令行参数
///
/// 此函数处理 -XX 特殊选项的预处理。
pub fn try_parse_from<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|s| s.into().to_string_lossy().into_owned())
        .collect();

    // 预处理 -XX 选项
    let processed_args = preprocess_args(&args);
    Cli::try_parse_from(processed_args)
}

/// 预处理命令行参数
///
/// 将 -XX 转换为 --everything 以便 clap 能够正确解析。
/// 同时处理 -X 选项，确保它不会与 -XX 冲突。
fn preprocess_args(args: &[String]) -> Vec<String> {
    let mut result = Vec::with_capacity(args.len());
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        if arg == "-XX" {
            // 将 -XX 转换为内部标记
            result.push("--everything".to_string());
        } else {
            result.push(arg.clone());
        }
        i += 1;
    }

    result
}

/// 打印帮助信息到标准错误（不带前导空行和Usage后的空行）
///
/// 格式完全对齐 procps-ng pmap 的输出
/// 用于错误情况下显示帮助
pub fn print_help_no_leading_newline() {
    eprintln!("Usage:");
    eprintln!(" pmap [options] PID [PID ...]");
    eprintln!();
    eprintln!("Options:");
    eprintln!(" -x, --extended              show details");
    eprintln!(" -X                          show even more details");
    eprintln!("            WARNING: format changes according to /proc/PID/smaps");
    eprintln!(" -XX                         show everything the kernel provides");
    eprintln!(" -c, --read-rc               read the default rc");
    eprintln!(" -C, --read-rc-from=<file>   read the rc from file");
    eprintln!(" -n, --create-rc             create new default rc");
    eprintln!(" -N, --create-rc-to=<file>   create new rc to file");
    eprintln!("            NOTE: pid arguments are not allowed with -n, -N");
    eprintln!(" -d, --device                show the device format");
    eprintln!(" -q, --quiet                 do not display header and footer");
    eprintln!(" -p, --show-path             show path in the mapping");
    eprintln!(" -A, --range=<low>[,<high>]  limit results to the given range");
    eprintln!();
    eprintln!(" -h, --help     display this help and exit");
    eprintln!(" -V, --version  output version information and exit");
    eprintln!();
    eprintln!("For more details see pmap(1).");
}

/// 打印帮助信息到标准错误（带前导空行）
///
/// 格式完全对齐 procps-ng pmap 的输出
/// 用于错误情况下显示帮助
pub fn print_help_to_stderr() {
    eprintln!();
    eprintln!("Usage:");
    eprintln!(" pmap [options] PID [PID ...]");
    eprintln!();
    eprintln!("Options:");
    eprintln!(" -x, --extended              show details");
    eprintln!(" -X                          show even more details");
    eprintln!("            WARNING: format changes according to /proc/PID/smaps");
    eprintln!(" -XX                         show everything the kernel provides");
    eprintln!(" -c, --read-rc               read the default rc");
    eprintln!(" -C, --read-rc-from=<file>   read the rc from file");
    eprintln!(" -n, --create-rc             create new default rc");
    eprintln!(" -N, --create-rc-to=<file>   create new rc to file");
    eprintln!("            NOTE: pid arguments are not allowed with -n, -N");
    eprintln!(" -d, --device                show the device format");
    eprintln!(" -q, --quiet                 do not display header and footer");
    eprintln!(" -p, --show-path             show path in the mapping");
    eprintln!(" -A, --range=<low>[,<high>]  limit results to the given range");
    eprintln!();
    eprintln!(" -h, --help     display this help and exit");
    eprintln!(" -V, --version  output version information and exit");
    eprintln!();
    eprintln!("For more details see pmap(1).");
}

/// 打印帮助信息到标准输出
///
/// 格式完全对齐 procps-ng pmap 的输出
/// 用于 -h/--help 选项
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" pmap [options] PID [PID ...]");
    println!();
    println!("Options:");
    println!(" -x, --extended              show details");
    println!(" -X                          show even more details");
    println!("            WARNING: format changes according to /proc/PID/smaps");
    println!(" -XX                         show everything the kernel provides");
    println!(" -c, --read-rc               read the default rc");
    println!(" -C, --read-rc-from=<file>   read the rc from file");
    println!(" -n, --create-rc             create new default rc");
    println!(" -N, --create-rc-to=<file>   create new rc to file");
    println!("            NOTE: pid arguments are not allowed with -n, -N");
    println!(" -d, --device                show the device format");
    println!(" -q, --quiet                 do not display header and footer");
    println!(" -p, --show-path             show path in the mapping");
    println!(" -A, --range=<low>[,<high>]  limit results to the given range");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see pmap(1).");
}

/// 打印版本信息到标准输出
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, clap::Error> {
        let mut full_args = vec!["pmap"];
        full_args.extend(args);
        try_parse_from(full_args)
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_cli_default_values() {
        let cli = parse_args(&["1234"]).unwrap();
        assert!(!cli.extended);
        assert!(!cli.detailed);
        assert!(!cli.everything);
        assert!(!cli.device);
        assert!(!cli.quiet);
        assert!(!cli.show_path);
        assert!(cli.range.is_none());
        assert!(!cli.read_rc);
        assert!(cli.read_rc_from.is_none());
        assert!(!cli.create_rc);
        assert!(cli.create_rc_to.is_none());
        assert!(!cli.help);
        assert!(!cli.version);
        assert_eq!(cli.pids, vec![1234]);
    }

    // ==================== PID 解析测试 ====================

    #[test]
    fn test_parse_single_pid() {
        let cli = parse_args(&["1234"]).unwrap();
        assert_eq!(cli.pids, vec![1234]);
    }

    #[test]
    fn test_parse_multiple_pids() {
        let cli = parse_args(&["1234", "5678", "9012"]).unwrap();
        assert_eq!(cli.pids, vec![1234, 5678, 9012]);
    }

    #[test]
    fn test_parse_no_pid() {
        // clap 允许空 PID 列表，验证由 Config 处理
        let cli = parse_args(&[]).unwrap();
        assert!(cli.pids.is_empty());
    }

    #[test]
    fn test_parse_invalid_pid() {
        let result = parse_args(&["abc"]);
        assert!(result.is_err());
    }

    // ==================== 显示格式测试 ====================

    #[test]
    fn test_parse_extended_short() {
        let cli = parse_args(&["-x", "1234"]).unwrap();
        assert!(cli.extended);
        assert_eq!(cli.pids, vec![1234]);
    }

    #[test]
    fn test_parse_extended_long() {
        let cli = parse_args(&["--extended", "1234"]).unwrap();
        assert!(cli.extended);
    }

    #[test]
    fn test_parse_detailed() {
        let cli = parse_args(&["-X", "1234"]).unwrap();
        assert!(cli.detailed);
    }

    #[test]
    fn test_parse_everything() {
        let cli = parse_args(&["-XX", "1234"]).unwrap();
        assert!(cli.everything);
        assert_eq!(cli.pids, vec![1234]);
    }

    #[test]
    fn test_parse_device_short() {
        let cli = parse_args(&["-d", "1234"]).unwrap();
        assert!(cli.device);
    }

    #[test]
    fn test_parse_device_long() {
        let cli = parse_args(&["--device", "1234"]).unwrap();
        assert!(cli.device);
    }

    // ==================== 其他选项测试 ====================

    #[test]
    fn test_parse_quiet_short() {
        let cli = parse_args(&["-q", "1234"]).unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_parse_quiet_long() {
        let cli = parse_args(&["--quiet", "1234"]).unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_parse_show_path_short() {
        let cli = parse_args(&["-p", "1234"]).unwrap();
        assert!(cli.show_path);
    }

    #[test]
    fn test_parse_show_path_long() {
        let cli = parse_args(&["--show-path", "1234"]).unwrap();
        assert!(cli.show_path);
    }

    // ==================== 地址范围测试 ====================

    #[test]
    fn test_parse_range_short() {
        let cli = parse_args(&["-A", "0x400000,0x500000", "1234"]).unwrap();
        assert_eq!(cli.range, Some("0x400000,0x500000".to_string()));
    }

    #[test]
    fn test_parse_range_long() {
        let cli = parse_args(&["--range=0x400000,0x500000", "1234"]).unwrap();
        assert_eq!(cli.range, Some("0x400000,0x500000".to_string()));
    }

    #[test]
    fn test_parse_range_low_only() {
        let cli = parse_args(&["-A", "0x400000", "1234"]).unwrap();
        assert_eq!(cli.range, Some("0x400000".to_string()));
    }

    // ==================== RC 文件选项测试 ====================

    #[test]
    fn test_parse_read_rc_short() {
        let cli = parse_args(&["-c", "1234"]).unwrap();
        assert!(cli.read_rc);
    }

    #[test]
    fn test_parse_read_rc_long() {
        let cli = parse_args(&["--read-rc", "1234"]).unwrap();
        assert!(cli.read_rc);
    }

    #[test]
    fn test_parse_read_rc_from_short() {
        let cli = parse_args(&["-C", "/tmp/pmaprc", "1234"]).unwrap();
        assert_eq!(cli.read_rc_from, Some("/tmp/pmaprc".to_string()));
    }

    #[test]
    fn test_parse_read_rc_from_long() {
        let cli = parse_args(&["--read-rc-from=/tmp/pmaprc", "1234"]).unwrap();
        assert_eq!(cli.read_rc_from, Some("/tmp/pmaprc".to_string()));
    }

    #[test]
    fn test_parse_create_rc_short() {
        let cli = parse_args(&["-n"]).unwrap();
        assert!(cli.create_rc);
        assert!(cli.pids.is_empty());
    }

    #[test]
    fn test_parse_create_rc_long() {
        let cli = parse_args(&["--create-rc"]).unwrap();
        assert!(cli.create_rc);
    }

    #[test]
    fn test_parse_create_rc_to_short() {
        let cli = parse_args(&["-N", "/tmp/pmaprc"]).unwrap();
        assert_eq!(cli.create_rc_to, Some("/tmp/pmaprc".to_string()));
    }

    #[test]
    fn test_parse_create_rc_to_long() {
        let cli = parse_args(&["--create-rc-to=/tmp/pmaprc"]).unwrap();
        assert_eq!(cli.create_rc_to, Some("/tmp/pmaprc".to_string()));
    }

    // ==================== 帮助和版本测试 ====================

    #[test]
    fn test_parse_help_short() {
        let cli = parse_args(&["-h"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_parse_help_long() {
        let cli = parse_args(&["--help"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_parse_version_short() {
        let cli = parse_args(&["-V"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_parse_version_long() {
        let cli = parse_args(&["--version"]).unwrap();
        assert!(cli.version);
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_parse_combined_options() {
        let cli = parse_args(&["-x", "-q", "-p", "-A", "0x400000", "1234", "5678"]).unwrap();
        assert!(cli.extended);
        assert!(cli.quiet);
        assert!(cli.show_path);
        assert_eq!(cli.range, Some("0x400000".to_string()));
        assert_eq!(cli.pids, vec![1234, 5678]);
    }

    #[test]
    fn test_parse_combined_long_options() {
        let cli = parse_args(&[
            "--extended",
            "--quiet",
            "--show-path",
            "--range=0x400000,0x500000",
            "1234",
        ])
        .unwrap();
        assert!(cli.extended);
        assert!(cli.quiet);
        assert!(cli.show_path);
        assert_eq!(cli.range, Some("0x400000,0x500000".to_string()));
    }

    #[test]
    fn test_parse_mixed_options() {
        let cli = parse_args(&["-x", "--quiet", "-p", "1234"]).unwrap();
        assert!(cli.extended);
        assert!(cli.quiet);
        assert!(cli.show_path);
    }

    #[test]
    fn test_parse_option_order_independence() {
        let cli1 = parse_args(&["-x", "-q", "1234"]).unwrap();
        let cli2 = parse_args(&["-q", "-x", "1234"]).unwrap();

        assert_eq!(cli1.extended, cli2.extended);
        assert_eq!(cli1.quiet, cli2.quiet);
        assert_eq!(cli1.pids, cli2.pids);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_parse_unknown_short_option() {
        let result = parse_args(&["-z", "1234"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_unknown_long_option() {
        let result = parse_args(&["--unknown", "1234"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_missing_range_value() {
        let result = parse_args(&["-A"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_missing_rc_file() {
        let result = parse_args(&["-C"]);
        assert!(result.is_err());
    }

    // ==================== 边界情况测试 ====================

    #[test]
    fn test_parse_very_large_pid() {
        let cli = parse_args(&["2147483647"]).unwrap(); // i32::MAX
        assert_eq!(cli.pids, vec![2147483647]);
    }

    #[test]
    fn test_parse_many_pids() {
        let pids: Vec<String> = (1..=100).map(|i| i.to_string()).collect();
        let args: Vec<&str> = pids.iter().map(|s| s.as_str()).collect();
        let cli = parse_args(&args).unwrap();
        assert_eq!(cli.pids.len(), 100);
    }

    // ==================== 辅助函数测试 ====================

    #[test]
    fn test_print_help_no_panic() {
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        print_version();
    }

    #[test]
    fn test_preprocess_args_xx() {
        let args = vec!["pmap".to_string(), "-XX".to_string(), "1234".to_string()];
        let processed = preprocess_args(&args);
        assert_eq!(processed, vec!["pmap", "--everything", "1234"]);
    }

    #[test]
    fn test_preprocess_args_no_xx() {
        let args = vec!["pmap".to_string(), "-x".to_string(), "1234".to_string()];
        let processed = preprocess_args(&args);
        assert_eq!(processed, vec!["pmap", "-x", "1234"]);
    }

    #[test]
    fn test_preprocess_args_x_and_xx() {
        let args = vec![
            "pmap".to_string(),
            "-X".to_string(),
            "-XX".to_string(),
            "1234".to_string(),
        ];
        let processed = preprocess_args(&args);
        assert_eq!(processed, vec!["pmap", "-X", "--everything", "1234"]);
    }
}

// ==================== 兼容层 ====================
// 为了保持与现有代码的兼容性，提供 ArgParser 适配器

use crate::types::Config;

/// 命令行参数解析器（兼容层）
///
/// 此结构体提供与旧版 ArgParser 兼容的 API。
/// 内部使用 clap 进行实际的参数解析。
///
/// # 示例
///
/// ```
/// use pmap::cli::ArgParser;
///
/// let args = vec!["pmap".to_string(), "1234".to_string()];
/// let mut parser = ArgParser::new(args);
/// let config = parser.parse().unwrap();
/// assert_eq!(config.pids, vec![1234]);
/// ```
pub struct ArgParser {
    args: Vec<String>,
}

impl ArgParser {
    /// 创建新的参数解析器
    ///
    /// # 参数
    ///
    /// - `args`: 命令行参数列表（通常来自 `std::env::args()`）
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }

    /// 解析命令行参数
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 成功解析的配置对象
    /// - `Err(String)`: 解析失败，包含错误信息
    ///   - "help": 用户请求帮助信息
    ///   - "version": 用户请求版本信息
    ///   - 其他: 错误描述
    pub fn parse(&mut self) -> Result<Config, String> {
        // 使用 clap 解析参数
        let cli = match try_parse_from(&self.args) {
            Ok(cli) => cli,
            Err(e) => {
                return Err(e.to_string());
            }
        };

        // 处理帮助和版本选项
        if cli.help {
            return Err("help".to_string());
        }
        if cli.version {
            return Err("version".to_string());
        }

        // 使用 Config::from_cli() 构建配置
        Config::from_cli(&cli).map_err(|e| e.to_string())
    }
}
