//! 命令行参数解析

use pico_args::Arguments;
use std::ffi::OsString;

/// vmstat - 报告虚拟内存统计信息
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// 显示活跃/非活跃内存
    pub active: bool,

    /// 显示自启动以来的 fork 数量
    pub forks: bool,

    /// 报告磁盘统计
    pub disk: bool,

    /// 报告磁盘统计摘要
    pub disk_sum: bool,

    /// 仅显示一次标题
    pub one_header: bool,

    /// 报告分区统计
    pub partition: Option<String>,

    /// 显示内存统计表
    pub stats: bool,

    /// 显示 slab 信息
    pub slabs: bool,

    /// 附加时间戳
    pub timestamp: bool,

    /// 宽输出
    pub wide: bool,

    /// 跳过第一行输出
    pub no_first: bool,

    /// 定义显示单位 (k=1000, K=1024, m=1000000, M=1048576)
    pub unit: Option<char>,

    /// 显示帮助信息
    pub help: bool,

    /// 显示版本信息
    pub version: bool,

    /// 更新间隔（秒）
    pub delay: Option<f64>,

    /// 更新次数
    pub count: Option<u64>,
}

impl Cli {
    /// 从参数列表解析 Cli
    pub fn try_parse_from<I, T>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut args_vec: Vec<OsString> = args.into_iter().map(|a| a.into()).collect();
        // 手动跳过程序名
        if !args_vec.is_empty() {
            args_vec.remove(0);
        }

        let mut args = Arguments::from_vec(args_vec);
        let mut cli = Cli::default();

        // 优先处理帮助和版本
        if args.contains(["-h", "--help"]) {
            cli.help = true;
            return Ok(cli);
        }

        if args.contains(["-V", "--version"]) {
            cli.version = true;
            return Ok(cli);
        }

        // 解析布尔标志
        cli.active = args.contains(["-a", "--active"]);
        cli.forks = args.contains(["-f", "--forks"]);
        cli.disk = args.contains(["-d", "--disk"]);
        cli.disk_sum = args.contains(["-D", "--disk-sum"]);
        cli.one_header = args.contains(["-n", "--one-header"]);
        cli.stats = args.contains(["-s", "--stats"]);
        cli.slabs = args.contains(["-m", "--slabs"]);
        cli.timestamp = args.contains(["-t", "--timestamp"]);
        cli.wide = args.contains(["-w", "--wide"]);
        cli.no_first = args.contains(["-y", "--no-first"]);

        // 解析带值的选项
        cli.partition = args.opt_value_from_str(["-p", "--partition"]).map_err(|_| "option requires an argument -- 'p'")?;
        cli.unit = args.opt_value_from_str(["-S", "--unit"]).map_err(|_| "option requires an argument -- 'S'")?;

        // 解析位置参数 (delay [count])
        let remaining = args.finish();
        
        let mut positional_args = Vec::new();
        for arg in remaining {
            let arg_str = arg.to_string_lossy().to_string();
            if arg_str.starts_with('-') && arg_str != "-" {
                if arg_str.starts_with("--") {
                    return Err(format!("vmstat: unrecognized option '{}'", arg_str));
                } else {
                    let short = arg_str.trim_start_matches('-').chars().next().unwrap_or(' ');
                    return Err(format!("vmstat: invalid option -- '{}'", short));
                }
            }
            positional_args.push(arg_str);
        }

        if !positional_args.is_empty() {
            let delay_str = &positional_args[0];
            cli.delay = delay_str.parse::<f64>().map(Some).map_err(|_| format!("vmstat: bad delay interval '{}'", delay_str))?;

            if positional_args.len() > 1 {
                let count_str = &positional_args[1];
                cli.count = count_str.parse::<u64>().map(Some).map_err(|_| format!("vmstat: bad iterations argument '{}'", count_str))?;
            }

            if positional_args.len() > 2 {
                return Err(format!("vmstat: unrecognized option '{}'", positional_args[2]));
            }
        }

        Ok(cli)
    }

    /// 解析命令行参数并处理退出
    pub fn parse_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        match Self::try_parse_from(args) {
            Ok(cli) => {
                if cli.help {
                    print_help();
                    std::process::exit(0);
                }
                if cli.version {
                    print_version();
                    std::process::exit(0);
                }
                cli
            }
            Err(msg) => {
                eprintln!("{}", msg);
                std::process::exit(1);
            }
        }
    }
}

/// 解析命令行参数 (库入口)
pub fn parse() -> Result<Cli, String> {
    let args: Vec<String> = std::env::args().collect();
    Cli::try_parse_from(args)
}

/// 打印帮助信息
pub fn print_help() {
    println!("Usage:");
    println!(" vmstat [options] [delay [count]]");
    println!();
    println!("Options:");
    println!(" -a, --active           显示活跃/非活跃内存");
    println!(" -f, --forks            显示自启动以来的 fork 数量");
    println!(" -m, --slabs            显示 slab 信息");
    println!(" -n, --one-header       仅显示一次标题");
    println!(" -s, --stats            显示内存统计表");
    println!(" -d, --disk             显示磁盘统计");
    println!(" -D, --disk-sum         显示磁盘统计摘要");
    println!(" -p, --partition <dev>  显示分区统计");
    println!(" -S, --unit <char>      定义显示单位");
    println!(" -w, --wide             宽输出");
    println!(" -t, --timestamp        显示时间戳");
    println!(" -y, --no-first         跳过第一行输出");
    println!(" -h, --help             显示此帮助信息");
    println!(" -V, --version          显示版本信息");
    println!();
    println!("For more details see vmstat(8).");
}

/// 打印版本信息
pub fn print_version() {
    println!("vmstat from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Cli {
        let mut full_args = vec!["vmstat".to_string()];
        full_args.extend(args.iter().map(|s| s.to_string()));
        Cli::try_parse_from(full_args).unwrap()
    }

    #[test]
    fn test_cli_default() {
        let cli = parse_args(&[]);
        assert!(!cli.active);
        assert!(!cli.forks);
        assert!(!cli.disk);
        assert!(!cli.disk_sum);
        assert!(!cli.one_header);
        assert!(cli.partition.is_none());
        assert!(!cli.stats);
        assert!(!cli.slabs);
        assert!(!cli.timestamp);
        assert!(!cli.wide);
        assert!(!cli.no_first);
        assert!(!cli.help);
        assert!(!cli.version);
        assert!(cli.unit.is_none());
        assert!(cli.delay.is_none());
        assert!(cli.count.is_none());
    }

    #[test]
    fn test_cli_active() {
        let cli = parse_args(&["-a"]);
        assert!(cli.active);
    }

    #[test]
    fn test_cli_forks() {
        let cli = parse_args(&["-f"]);
        assert!(cli.forks);
    }

    #[test]
    fn test_cli_delay() {
        let cli = parse_args(&["2"]);
        assert_eq!(cli.delay, Some(2.0));
    }

    #[test]
    fn test_cli_delay_and_count() {
        let cli = parse_args(&["2", "5"]);
        assert_eq!(cli.delay, Some(2.0));
        assert_eq!(cli.count, Some(5));
    }

    #[test]
    fn test_cli_long_options() {
        let cli = parse_args(&["--active", "--wide", "--timestamp"]);
        assert!(cli.active);
        assert!(cli.wide);
        assert!(cli.timestamp);
    }
}
