//! 命令行参数解析

use clap::Parser;

/// vmstat - 报告虚拟内存统计信息
#[derive(Parser, Debug, Clone)]
#[command(
    name = "vmstat",
    version,
    about = "报告虚拟内存统计信息",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 显示活跃/非活跃内存
    #[arg(short = 'a', long = "active")]
    pub active: bool,

    /// 显示自启动以来的 fork 数量
    #[arg(short = 'f', long = "forks")]
    pub forks: bool,

    /// 报告磁盘统计
    #[arg(short = 'd', long = "disk")]
    pub disk: bool,

    /// 报告磁盘统计摘要
    #[arg(short = 'D', long = "disk-sum")]
    pub disk_sum: bool,

    /// 仅显示一次标题
    #[arg(short = 'n', long = "one-header")]
    pub one_header: bool,

    /// 报告分区统计
    #[arg(short = 'p', long = "partition", value_name = "DEVICE")]
    pub partition: Option<String>,

    /// 显示内存统计表
    #[arg(short = 's', long = "stats")]
    pub stats: bool,

    /// 显示 slab 信息
    #[arg(short = 'm', long = "slabs")]
    pub slabs: bool,

    /// 附加时间戳
    #[arg(short = 't', long = "timestamp")]
    pub timestamp: bool,

    /// 宽输出
    #[arg(short = 'w', long = "wide")]
    pub wide: bool,

    /// 跳过第一行输出
    #[arg(short = 'y', long = "no-first")]
    pub no_first: bool,

    /// 定义显示单位 (k=1000, K=1024, m=1000000, M=1048576)
    #[arg(short = 'S', long = "unit", value_name = "CHAR")]
    pub unit: Option<char>,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 更新间隔（秒）
    #[arg(value_name = "DELAY")]
    pub delay: Option<f64>,

    /// 更新次数
    #[arg(value_name = "COUNT")]
    pub count: Option<u64>,
}

impl Cli {
    /// 解析命令行参数
    pub fn parse_args() -> Self {
        // 使用 try_parse 来捕获错误
        let cli = match Self::try_parse() {
            Ok(cli) => cli,
            Err(err) => {
                // 提取错误信息并以 vmstat 格式输出
                let msg = extract_error_message(&err.to_string());
                eprintln!("{}", msg);
                std::process::exit(1);
            }
        };
        
        // 处理帮助和版本选项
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
}

/// 解析命令行参数
pub fn parse() -> Result<Cli, String> {
    match Cli::try_parse() {
        Ok(cli) => Ok(cli),
        Err(err) => {
            let msg = extract_error_message(&err.to_string());
            Err(msg)
        }
    }
}

/// 提取clap错误信息并转换为vmstat格式
fn extract_error_message(err_msg: &str) -> String {
    // 提取错误的核心信息
    if let Some(line) = err_msg.lines().find(|l| l.contains("error:")) {
        if let Some(msg) = line.strip_prefix("error: ") {
            return format!("vmstat: {}", msg);
        }
    }
    
    // 如果找不到特定格式，返回通用错误
    "vmstat: invalid argument".to_string()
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
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_default() {
        let cli = Cli::parse_from(["vmstat"]);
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
        let cli = Cli::parse_from(["vmstat", "-a"]);
        assert!(cli.active);
    }

    #[test]
    fn test_cli_forks() {
        let cli = Cli::parse_from(["vmstat", "-f"]);
        assert!(cli.forks);
    }

    #[test]
    fn test_cli_disk() {
        let cli = Cli::parse_from(["vmstat", "-d"]);
        assert!(cli.disk);
    }

    #[test]
    fn test_cli_disk_sum() {
        let cli = Cli::parse_from(["vmstat", "-D"]);
        assert!(cli.disk_sum);
    }

    #[test]
    fn test_cli_one_header() {
        let cli = Cli::parse_from(["vmstat", "-n"]);
        assert!(cli.one_header);
    }

    #[test]
    fn test_cli_partition() {
        let cli = Cli::parse_from(["vmstat", "-p", "sda1"]);
        assert_eq!(cli.partition, Some("sda1".to_string()));
    }

    #[test]
    fn test_cli_stats() {
        let cli = Cli::parse_from(["vmstat", "-s"]);
        assert!(cli.stats);
    }

    #[test]
    fn test_cli_slabs() {
        let cli = Cli::parse_from(["vmstat", "-m"]);
        assert!(cli.slabs);
    }

    #[test]
    fn test_cli_timestamp() {
        let cli = Cli::parse_from(["vmstat", "-t"]);
        assert!(cli.timestamp);
    }

    #[test]
    fn test_cli_wide() {
        let cli = Cli::parse_from(["vmstat", "-w"]);
        assert!(cli.wide);
    }

    #[test]
    fn test_cli_no_first() {
        let cli = Cli::parse_from(["vmstat", "-y"]);
        assert!(cli.no_first);
    }

    #[test]
    fn test_cli_help() {
        let cli = Cli::parse_from(["vmstat", "-h"]);
        assert!(cli.help);
    }

    #[test]
    fn test_cli_version() {
        let cli = Cli::parse_from(["vmstat", "-V"]);
        assert!(cli.version);
    }

    #[test]
    fn test_cli_unit() {
        let cli = Cli::parse_from(["vmstat", "-S", "k"]);
        assert_eq!(cli.unit, Some('k'));
    }

    #[test]
    fn test_cli_delay() {
        let cli = Cli::parse_from(["vmstat", "2"]);
        assert_eq!(cli.delay, Some(2.0));
    }

    #[test]
    fn test_cli_delay_and_count() {
        let cli = Cli::parse_from(["vmstat", "2", "5"]);
        assert_eq!(cli.delay, Some(2.0));
        assert_eq!(cli.count, Some(5));
    }

    #[test]
    fn test_cli_long_options() {
        let cli = Cli::parse_from(["vmstat", "--active", "--wide", "--timestamp"]);
        assert!(cli.active);
        assert!(cli.wide);
        assert!(cli.timestamp);
    }

    #[test]
    fn test_cli_combined_options() {
        let cli = Cli::parse_from(["vmstat", "-a", "-w", "-t", "1", "10"]);
        assert!(cli.active);
        assert!(cli.wide);
        assert!(cli.timestamp);
        assert_eq!(cli.delay, Some(1.0));
        assert_eq!(cli.count, Some(10));
    }

    #[test]
    fn test_parse_with_options() {
        // This test would need to mock std::env::args, so we'll skip it
        // and rely on the Cli::parse_from tests above
    }

    #[test]
    fn test_extract_error_message() {
        let err = "error: unexpected argument '--invalid'";
        let msg = extract_error_message(err);
        assert!(msg.starts_with("vmstat:"));
    }
}
