//! 命令行参数解析模块
//!
//! 使用 pico-args 定义 w 命令的所有命令行选项。

use pico_args::Arguments;
use std::ffi::OsString;

use crate::config::Config;
use crate::error::WError;

/// w - 显示当前登录用户及其活动
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// Do not print header
    pub no_header: bool,

    /// Short format
    pub short: bool,

    /// Toggle FROM field
    pub from: bool,

    /// Ignore current process username
    pub no_current: bool,

    /// Display IP address instead of hostname
    pub ip_addr: bool,

    /// Old style output
    pub old_style: bool,

    /// Print help information
    pub help: bool,

    /// Print version information
    pub version: bool,

    /// Users to show
    pub users: Vec<String>,
}

impl Cli {
    pub fn try_parse_from<I, T>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut args_vec: Vec<OsString> = args.into_iter().map(|a| a.into()).collect();
        if !args_vec.is_empty() {
            args_vec.remove(0); // 跳过程序名
        }

        let mut args = Arguments::from_vec(args_vec);
        let mut cli = Cli::default();

        if args.contains(["-h", "--no-header"]) {
            cli.no_header = true;
        }

        // help 和 no-header 在 -h 上有冲突，但是上游 w 的 -h 是 no-header，--help 才是帮助
        if args.contains("--help") {
            cli.help = true;
            return Ok(cli);
        }

        if args.contains(["-V", "--version"]) {
            cli.version = true;
            return Ok(cli);
        }

        cli.short = args.contains(["-s", "--short"]);
        cli.from = args.contains(["-f", "--from"]);
        cli.no_current = args.contains(["-u", "--no-current"]);
        cli.ip_addr = args.contains(["-i", "--ip-addr"]);
        cli.old_style = args.contains(["-o", "--old-style"]);

        let remaining = args.finish();
        
        // 任何剩余的参数都被视为要过滤的用户
        for arg in remaining {
            let arg_str = arg.to_string_lossy().to_string();
            if arg_str.starts_with("-") {
                return Err(format!("invalid option -- '{}'", arg_str.trim_start_matches('-').chars().next().unwrap_or(' ')));
            }
            cli.users.push(arg_str);
        }

        Ok(cli)
    }
}

/// 解析命令行参数并返回配置
pub fn parse() -> Result<Config, WError> {
    let args: Vec<String> = std::env::args().collect();
    
    // 尝试解析命令行参数
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error_msg) => {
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
    println!("w from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}