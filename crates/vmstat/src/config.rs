//! 运行时配置

use crate::cli::Cli;
use crate::error::VmstatError;
use crate::types::{DisplayUnit, OutputMode};

/// 运行时配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 输出模式
    pub mode: OutputMode,
    /// 更新间隔（秒）
    pub interval: Option<f64>,
    /// 更新次数
    pub count: Option<u64>,
    /// 是否显示活跃/非活跃内存
    pub active: bool,
    /// 是否使用宽格式
    pub wide: bool,
    /// 是否显示时间戳
    pub timestamp: bool,
    /// 是否仅显示一次标题
    pub one_header: bool,
    /// 是否跳过第一行输出
    pub no_first: bool,
    /// 指定分区
    pub partition: Option<String>,
    /// 显示单位
    pub unit: DisplayUnit,
}

impl Config {
    /// 从 CLI 参数创建配置
    pub fn from_cli(cli: &Cli) -> Result<Self, VmstatError> {
        // 确定输出模式
        let mode = Self::determine_mode(cli)?;

        // 验证参数
        Self::validate_args(cli)?;

        // 解析单位
        let unit = if let Some(unit_char) = cli.unit {
            DisplayUnit::from_char(unit_char).ok_or_else(|| {
                VmstatError::InvalidArgument(format!(
                    "无效的单位字符: '{}'. 有效值: k, K, m, M",
                    unit_char
                ))
            })?
        } else {
            DisplayUnit::default()
        };

        Ok(Self {
            mode,
            interval: cli.delay,
            count: cli.count,
            active: cli.active,
            wide: cli.wide,
            timestamp: cli.timestamp,
            one_header: cli.one_header,
            no_first: cli.no_first,
            partition: cli.partition.clone(),
            unit,
        })
    }

    /// 确定输出模式
    fn determine_mode(cli: &Cli) -> Result<OutputMode, VmstatError> {
        let mut mode_count = 0;
        let mut selected_mode = OutputMode::Default;

        if cli.forks {
            mode_count += 1;
            selected_mode = OutputMode::Forks;
        }
        if cli.stats {
            mode_count += 1;
            selected_mode = OutputMode::MemoryStats;
        }
        if cli.disk {
            mode_count += 1;
            selected_mode = OutputMode::DiskStats;
        }
        if cli.disk_sum {
            mode_count += 1;
            selected_mode = OutputMode::DiskSummary;
        }
        if cli.partition.is_some() {
            mode_count += 1;
            selected_mode = OutputMode::PartitionStats;
        }
        if cli.slabs {
            mode_count += 1;
            selected_mode = OutputMode::SlabInfo;
        }

        // 只能选择一种输出模式
        if mode_count > 1 {
            return Err(VmstatError::InvalidArgument(
                "只能指定一种输出模式".to_string(),
            ));
        }

        Ok(selected_mode)
    }

    /// 验证参数
    fn validate_args(cli: &Cli) -> Result<(), VmstatError> {
        // 验证延迟值
        if let Some(delay) = cli.delay {
            if delay <= 0.0 {
                return Err(VmstatError::InvalidArgument("延迟值必须大于 0".to_string()));
            }
        }

        // 验证计数值
        if let Some(count) = cli.count {
            if count == 0 {
                return Err(VmstatError::InvalidArgument("计数值必须大于 0".to_string()));
            }
        }

        // 如果指定了计数，必须指定延迟
        if cli.count.is_some() && cli.delay.is_none() {
            return Err(VmstatError::InvalidArgument(
                "指定计数时必须指定延迟".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: OutputMode::Default,
            interval: None,
            count: None,
            active: false,
            wide: false,
            timestamp: false,
            one_header: false,
            no_first: false,
            partition: None,
            unit: DisplayUnit::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.mode, OutputMode::Default);
        assert!(config.interval.is_none());
        assert!(config.count.is_none());
        assert!(!config.active);
        assert!(!config.wide);
        assert!(!config.timestamp);
        assert!(!config.one_header);
        assert!(config.partition.is_none());
    }

    fn cli_from_args(args: &[&str]) -> Cli {
        let mut full_args = vec!["vmstat".to_string()];
        full_args.extend(args.iter().map(|s| s.to_string()));
        Cli::try_parse_from(full_args).unwrap()
    }

    #[test]
    fn test_config_from_cli_default() {
        let cli = cli_from_args(&[]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::Default);
        assert!(!config.active);
    }

    #[test]
    fn test_config_from_cli_with_options() {
        let cli = cli_from_args(&["-a", "-w", "-t"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.active);
        assert!(config.wide);
        assert!(config.timestamp);
    }

    #[test]
    fn test_config_memory_stats_mode() {
        let cli = cli_from_args(&["-s"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::MemoryStats);
    }

    #[test]
    fn test_config_disk_stats_mode() {
        let cli = cli_from_args(&["-d"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::DiskStats);
    }

    #[test]
    fn test_config_disk_summary_mode() {
        let cli = cli_from_args(&["-D"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::DiskSummary);
    }

    #[test]
    fn test_config_partition_mode() {
        let cli = cli_from_args(&["-p", "sda1"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::PartitionStats);
        assert_eq!(config.partition, Some("sda1".to_string()));
    }

    #[test]
    fn test_config_slab_mode() {
        let cli = cli_from_args(&["-m"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, OutputMode::SlabInfo);
    }

    #[test]
    fn test_config_with_delay() {
        let cli = cli_from_args(&["2"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.interval, Some(2.0));
    }

    #[test]
    fn test_config_with_delay_and_count() {
        let cli = cli_from_args(&["2", "5"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.interval, Some(2.0));
        assert_eq!(config.count, Some(5));
    }

    #[test]
    fn test_config_multiple_modes_error() {
        let cli = cli_from_args(&["-s", "-d"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            VmstatError::InvalidArgument(_)
        ));
    }

    #[test]
    fn test_config_invalid_delay() {
        let cli = cli_from_args(&["0"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_count_without_delay() {
        // 注意：clap 不允许只指定 count 而不指定 delay
        // 这个测试验证我们的验证逻辑
        let cli = Cli {
            active: false,
            forks: false,
            disk: false,
            disk_sum: false,
            one_header: false,
            partition: None,
            stats: false,
            slabs: false,
            timestamp: false,
            wide: false,
            no_first: false,
            unit: None,
            help: false,
            version: false,
            delay: None,
            count: Some(5),
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_clone() {
        let config1 = Config::default();
        let config2 = config1.clone();
        assert_eq!(config1.mode, config2.mode);
        assert_eq!(config1.active, config2.active);
    }
}
