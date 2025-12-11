//! 命令行参数解析模块
//!
//! 使用 clap 定义 w 命令的所有命令行选项。

use clap::Parser;

use crate::config::Config;
use crate::error::WError;

/// w - 显示当前登录用户及其活动
#[derive(Parser, Debug)]
#[command(
    name = "w",
    version,
    about = "Show who is logged on and what they are doing",
    disable_help_flag = true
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

    /// Print help information
    #[arg(long = "help")]
    pub help: bool,

    /// User to show
    #[arg()]
    pub user: Option<String>,
}

/// 解析命令行参数并返回配置
pub fn parse() -> Result<Config, WError> {
    let cli = Cli::parse();

    // 处理帮助选项
    if cli.help {
        print_help();
        std::process::exit(0);
    }

    Config::from_cli(&cli)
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
     --help          display this help and exit
 -V, --version       output version information and exit"
    );
}
