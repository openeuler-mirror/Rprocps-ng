//! 命令行参数解析模块
//!
//! 使用 clap 定义 w 命令的所有命令行选项。

use clap::Parser;

use crate::config::Config;
use crate::error::WError;

/// w - 显示当前登录用户及其活动
#[derive(Parser, Debug, Clone)]
#[command(
    name = "w",
    version,
    about = "Show who is logged on and what they are doing",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// Do not print header
    #[arg(short = 'h', long = "no-header")]
    pub no_header: bool,

    /// Short format
    #[arg(short = 's', long = "short")]
    pub short: bool,

    /// Toggle FROM field
    #[arg(short = 'f', long = "from")]
    pub from: bool,

    /// Ignore current process username
    #[arg(short = 'u', long = "no-current")]
    pub no_current: bool,

    /// Display IP address instead of hostname
    #[arg(short = 'i', long = "ip-addr")]
    pub ip_addr: bool,

    /// Old style output
    #[arg(short = 'o', long = "old-style")]
    pub old_style: bool,

    /// Print help information
    #[arg(long = "help")]
    pub help: bool,

    /// Print version information
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// Users to show
    #[arg(value_name = "user")]
    pub users: Vec<String>,
}

/// 解析命令行参数并返回配置
pub fn parse() -> Result<Config, WError> {
    // 尝试解析命令行参数
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // 提取错误信息并转换为 w 格式
            let error_msg = extract_error_message(&e);
            eprintln!("w: {}", error_msg);
            return Err(WError::InvalidArgument(error_msg));
        }
    };

    // 处理帮助选项
    if cli.help {
        print_help();
        std::process::exit(0);
    }

    // 处理版本选项
    if cli.version {
        print_version();
        std::process::exit(0);
    }

    Config::from_cli(&cli)
}

/// 提取 clap 错误信息
fn extract_error_message(error: &clap::Error) -> String {
    let error_str = error.to_string();
    
    // 提取实际的错误信息，去掉 clap 的格式化
    if let Some(line) = error_str.lines().next() {
        // 移除 "error: " 前缀
        if let Some(msg) = line.strip_prefix("error: ") {
            return msg.to_string();
        }
        return line.to_string();
    }
    
    error_str
}

/// 打印帮助信息
pub fn print_help() {
    println!(
        "Usage:
 w [options] [user]

Options:
 -h, --no-header     do not print header
 -s, --short         short format
 -f, --from          toggle from (remote hostname) field
 -u, --no-current    ignore current process username
 -i, --ip-addr       display IP address instead of hostname
 -o, --old-style     old style output
     --help          display this help and exit
 -V, --version       output version information and exit"
    );
}

/// 打印版本信息
pub fn print_version() {
    println!("w from rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}
