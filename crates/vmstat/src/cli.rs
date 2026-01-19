//! 命令行参数解析

use clap::Parser;

/// vmstat - 报告虚拟内存统计信息
#[derive(Parser, Debug)]
#[command(name = "vmstat", version, about = "报告虚拟内存统计信息")]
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
        Self::parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_default() {
        let cli = Cli::parse_from(&["vmstat"]);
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
        assert!(cli.delay.is_none());
        assert!(cli.count.is_none());
    }

    #[test]
    fn test_cli_active() {
        let cli = Cli::parse_from(&["vmstat", "-a"]);
        assert!(cli.active);
    }

    #[test]
    fn test_cli_forks() {
        let cli = Cli::parse_from(&["vmstat", "-f"]);
        assert!(cli.forks);
    }

    #[test]
    fn test_cli_disk() {
        let cli = Cli::parse_from(&["vmstat", "-d"]);
        assert!(cli.disk);
    }

    #[test]
    fn test_cli_disk_sum() {
        let cli = Cli::parse_from(&["vmstat", "-D"]);
        assert!(cli.disk_sum);
    }

    #[test]
    fn test_cli_one_header() {
        let cli = Cli::parse_from(&["vmstat", "-n"]);
        assert!(cli.one_header);
    }

    #[test]
    fn test_cli_partition() {
        let cli = Cli::parse_from(&["vmstat", "-p", "sda1"]);
        assert_eq!(cli.partition, Some("sda1".to_string()));
    }

    #[test]
    fn test_cli_stats() {
        let cli = Cli::parse_from(&["vmstat", "-s"]);
        assert!(cli.stats);
    }

    #[test]
    fn test_cli_slabs() {
        let cli = Cli::parse_from(&["vmstat", "-m"]);
        assert!(cli.slabs);
    }

    #[test]
    fn test_cli_timestamp() {
        let cli = Cli::parse_from(&["vmstat", "-t"]);
        assert!(cli.timestamp);
    }

    #[test]
    fn test_cli_wide() {
        let cli = Cli::parse_from(&["vmstat", "-w"]);
        assert!(cli.wide);
    }

    #[test]
    fn test_cli_delay() {
        let cli = Cli::parse_from(&["vmstat", "2"]);
        assert_eq!(cli.delay, Some(2.0));
    }

    #[test]
    fn test_cli_delay_and_count() {
        let cli = Cli::parse_from(&["vmstat", "2", "5"]);
        assert_eq!(cli.delay, Some(2.0));
        assert_eq!(cli.count, Some(5));
    }

    #[test]
    fn test_cli_long_options() {
        let cli = Cli::parse_from(&["vmstat", "--active", "--wide", "--timestamp"]);
        assert!(cli.active);
        assert!(cli.wide);
        assert!(cli.timestamp);
    }

    #[test]
    fn test_cli_combined_options() {
        let cli = Cli::parse_from(&["vmstat", "-a", "-w", "-t", "1", "10"]);
        assert!(cli.active);
        assert!(cli.wide);
        assert!(cli.timestamp);
        assert_eq!(cli.delay, Some(1.0));
        assert_eq!(cli.count, Some(10));
    }
}
