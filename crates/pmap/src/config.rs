//! 配置管理模块
//!
//! 提供配置的构建、验证和管理功能。

use crate::cli::Cli;
use crate::error::{PmapError, Result};
use crate::types::{AddressRange, Config, DisplayFormat, RcConfig, RcOption};

impl Config {
    /// 从 CLI 参数构建配置
    ///
    /// 根据命令行参数创建配置对象。此方法处理显示格式的优先级：
    /// -XX > -X > -x > -d
    ///
    /// # 参数
    ///
    /// - `cli`: 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 成功返回配置对象，失败返回错误信息。
    ///
    /// # 示例
    ///
    /// ```
    /// use pmap::cli::Cli;
    /// use pmap::types::{Config, DisplayFormat};
    ///
    /// // 假设 cli 是从命令行解析得到的
    /// // let config = Config::from_cli(&cli)?;
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 检查互斥选项
        Self::check_mutually_exclusive_options(cli)?;

        let mut config = Config::new();

        // 设置 PID 列表
        config.pids = cli.pids.clone();

        // 设置显示格式（优先级：-XX > -X > -x > -d）
        config.format = Self::determine_format(cli);

        // 设置其他选项
        config.quiet = cli.quiet;
        config.show_path = cli.show_path;

        // 解析地址范围
        if let Some(ref range_str) = cli.range {
            config.range = Some(AddressRange::parse(range_str)?);
        }

        // 设置 RC 选项
        config.rc_option = Self::determine_rc_option(cli);

        Ok(config)
    }

    /// 检查互斥选项
    ///
    /// 原生 pmap 中，-c, -C, -d, -n, -N, -x, -X 选项是互斥的。
    fn check_mutually_exclusive_options(cli: &Cli) -> Result<()> {
        let mut count = 0;

        // RC 相关选项
        if cli.read_rc {
            count += 1;
        }
        if cli.read_rc_from.is_some() {
            count += 1;
        }
        if cli.create_rc {
            count += 1;
        }
        if cli.create_rc_to.is_some() {
            count += 1;
        }

        // 显示格式选项
        if cli.extended {
            count += 1;
        }
        if cli.detailed || cli.everything {
            count += 1;
        }
        if cli.device {
            count += 1;
        }

        if count > 1 {
            return Err(PmapError::InvalidArgument(
                "options -c, -C, -d, -n, -N, -x, -X are mutually exclusive".to_string(),
            ));
        }

        Ok(())
    }

    /// 确定显示格式
    ///
    /// 根据 CLI 参数确定显示格式，遵循优先级：-XX > -X > -x > -d
    ///
    /// # 参数
    ///
    /// - `cli`: 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 返回确定的显示格式
    fn determine_format(cli: &Cli) -> DisplayFormat {
        if cli.everything {
            DisplayFormat::Everything
        } else if cli.detailed {
            DisplayFormat::Detailed
        } else if cli.extended {
            DisplayFormat::Extended
        } else if cli.device {
            DisplayFormat::Device
        } else {
            DisplayFormat::Default
        }
    }

    /// 确定 RC 选项
    ///
    /// 根据 CLI 参数确定 RC 文件操作选项
    ///
    /// # 参数
    ///
    /// - `cli`: 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 返回确定的 RC 选项
    fn determine_rc_option(cli: &Cli) -> RcOption {
        if cli.create_rc {
            RcOption::Create
        } else if let Some(ref path) = cli.create_rc_to {
            RcOption::CreateTo(path.clone())
        } else if cli.read_rc {
            RcOption::Read
        } else if let Some(ref path) = cli.read_rc_from {
            RcOption::ReadFrom(path.clone())
        } else {
            RcOption::None
        }
    }

    /// 验证配置的有效性
    ///
    /// 检查所有配置项是否有效，包括：
    /// - PID 列表不为空且所有 PID 有效（除非是 RC 创建操作）
    /// - 地址范围有效（如果指定）
    ///
    /// # 返回值
    ///
    /// 如果配置有效返回 Ok(())，否则返回错误信息。
    ///
    /// # 示例
    ///
    /// ```
    /// use pmap::types::Config;
    /// use pmap::config::ConfigExt;
    ///
    /// let config = Config::new().with_pids(vec![1]);
    /// assert!(config.validate().is_ok());
    ///
    /// let invalid_config = Config::new();
    /// assert!(invalid_config.validate().is_err());
    /// ```
    pub fn validate(&self) -> Result<()> {
        // 如果是创建 RC 文件操作，不允许有 PID
        if matches!(self.rc_option, RcOption::Create | RcOption::CreateTo(_)) {
            if !self.pids.is_empty() {
                return Err(PmapError::InvalidArgument(
                    "创建 RC 文件时不允许指定进程 ID（-n 和 -N 选项不接受 PID 参数）".to_string(),
                ));
            }
        } else {
            // 其他情况需要验证 PID
            self.validate_pids()?;
        }
        self.validate_range()?;
        Ok(())
    }

    /// 验证 PID 列表
    ///
    /// 检查：
    /// - PID 列表不为空
    /// - 所有 PID 都是正数
    ///
    /// # 返回值
    ///
    /// 如果 PID 列表有效返回 Ok(())，否则返回错误信息。
    pub fn validate_pids(&self) -> Result<()> {
        if self.pids.is_empty() {
            return Err(PmapError::InvalidArgument(
                "至少需要指定一个进程 ID".to_string(),
            ));
        }

        for &pid in &self.pids {
            if pid <= 0 {
                return Err(PmapError::InvalidArgument(format!(
                    "无效的进程 ID: {}（必须是正数）",
                    pid
                )));
            }
        }

        Ok(())
    }

    /// 验证地址范围
    ///
    /// 如果指定了地址范围，检查：
    /// - 起始地址小于等于结束地址（如果指定了结束地址）
    ///
    /// # 返回值
    ///
    /// 如果地址范围有效返回 Ok(())，否则返回错误信息。
    pub fn validate_range(&self) -> Result<()> {
        if let Some(range) = &self.range {
            if let Some(high) = range.high {
                if range.low > high {
                    return Err(PmapError::InvalidArgument(format!(
                        "无效的地址范围: 起始地址 0x{:x} 大于结束地址 0x{:x}",
                        range.low, high
                    )));
                }
            }
        }

        Ok(())
    }
}

/// 配置扩展 trait
///
/// 为 Config 提供额外的辅助方法。
pub trait ConfigExt {
    /// 验证配置
    fn validate(&self) -> Result<()>;

    /// 验证 PID 列表
    fn validate_pids(&self) -> Result<()>;

    /// 验证地址范围
    fn validate_range(&self) -> Result<()>;
}

impl ConfigExt for Config {
    fn validate(&self) -> Result<()> {
        Config::validate(self)
    }

    fn validate_pids(&self) -> Result<()> {
        Config::validate_pids(self)
    }

    fn validate_range(&self) -> Result<()> {
        Config::validate_range(self)
    }
}

/// 配置构建器
///
/// 提供更灵活的配置构建方式。
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// 创建新的配置构建器
    pub fn new() -> Self {
        Self {
            config: Config::new(),
        }
    }

    /// 添加单个 PID
    pub fn add_pid(mut self, pid: i32) -> Self {
        self.config.pids.push(pid);
        self
    }

    /// 添加多个 PID
    pub fn add_pids(mut self, pids: &[i32]) -> Self {
        self.config.pids.extend_from_slice(pids);
        self
    }

    /// 设置 PID 列表（替换现有列表）
    pub fn pids(mut self, pids: Vec<i32>) -> Self {
        self.config.pids = pids;
        self
    }

    /// 设置显示格式
    pub fn format(mut self, format: DisplayFormat) -> Self {
        self.config.format = format;
        self
    }

    /// 设置是否显示完整路径
    pub fn show_path(mut self, show_path: bool) -> Self {
        self.config.show_path = show_path;
        self
    }

    /// 设置是否安静模式
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.config.quiet = quiet;
        self
    }

    /// 设置地址范围
    pub fn range(mut self, low: u64, high: Option<u64>) -> Self {
        self.config.range = Some(AddressRange::new(low, high));
        self
    }

    /// 设置 RC 选项
    pub fn rc_option(mut self, rc_option: RcOption) -> Self {
        self.config.rc_option = rc_option;
        self
    }

    /// 设置 RC 配置
    pub fn rc_config(mut self, rc_config: Option<RcConfig>) -> Self {
        self.config.rc_config = rc_config;
        self
    }

    /// 构建并验证配置
    ///
    /// # 返回值
    ///
    /// 如果配置有效返回 Ok(Config)，否则返回错误信息。
    pub fn build(self) -> Result<Config> {
        self.config.validate()?;
        Ok(self.config)
    }

    /// 构建配置（不验证）
    ///
    /// 用于需要手动验证的场景。
    pub fn build_unchecked(self) -> Config {
        self.config
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::try_parse_from;

    // ==================== from_cli() 测试 ====================

    /// 辅助函数：从参数列表创建 Cli
    fn cli_from_args(args: &[&str]) -> Cli {
        let mut full_args = vec!["pmap"];
        full_args.extend(args);
        try_parse_from(full_args).unwrap()
    }

    #[test]
    fn test_from_cli_basic() {
        let cli = cli_from_args(&["1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.pids, vec![1234]);
        assert_eq!(config.format, DisplayFormat::Default);
        assert!(!config.quiet);
        assert!(!config.show_path);
        assert!(config.range.is_none());
        assert_eq!(config.rc_option, RcOption::None);
    }

    #[test]
    fn test_from_cli_multiple_pids() {
        let cli = cli_from_args(&["1234", "5678", "9012"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.pids, vec![1234, 5678, 9012]);
    }

    #[test]
    fn test_from_cli_extended_format() {
        let cli = cli_from_args(&["-x", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, DisplayFormat::Extended);
    }

    #[test]
    fn test_from_cli_detailed_format() {
        let cli = cli_from_args(&["-X", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, DisplayFormat::Detailed);
    }

    #[test]
    fn test_from_cli_everything_format() {
        let cli = cli_from_args(&["-XX", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, DisplayFormat::Everything);
    }

    #[test]
    fn test_from_cli_device_format() {
        let cli = cli_from_args(&["-d", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, DisplayFormat::Device);
    }

    #[test]
    fn test_from_cli_format_priority_xx_over_x() {
        // -XX 和 -X 是互斥的，但 -XX 会被转换为 --everything
        // 所以这个测试只测试 -XX 单独使用
        let cli = cli_from_args(&["-XX", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, DisplayFormat::Everything);
    }

    #[test]
    fn test_from_cli_format_priority_x_over_extended() {
        // -X 和 -x 是互斥的，所以这个测试应该验证互斥检查
        let cli = cli_from_args(&["-x", "-X", "1234"]);
        let result = Config::from_cli(&cli);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("mutually exclusive"));
    }

    #[test]
    fn test_from_cli_format_priority_extended_over_device() {
        // -x 和 -d 是互斥的，所以这个测试应该验证互斥检查
        let cli = cli_from_args(&["-d", "-x", "1234"]);
        let result = Config::from_cli(&cli);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("mutually exclusive"));
    }

    #[test]
    fn test_from_cli_format_priority_all() {
        // 所有格式选项是互斥的，所以这个测试应该验证互斥检查
        let cli = cli_from_args(&["-d", "-x", "-X", "-XX", "1234"]);
        let result = Config::from_cli(&cli);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("mutually exclusive"));
    }

    #[test]
    fn test_from_cli_quiet_mode() {
        let cli = cli_from_args(&["-q", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.quiet);
    }

    #[test]
    fn test_from_cli_show_path() {
        let cli = cli_from_args(&["-p", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.show_path);
    }

    #[test]
    fn test_from_cli_range() {
        let cli = cli_from_args(&["-A", "0x1000,0x2000", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.range.is_some());
        let range = config.range.unwrap();
        assert_eq!(range.low, 0x1000);
        assert_eq!(range.high, Some(0x2000));
    }

    #[test]
    fn test_from_cli_range_low_only() {
        let cli = cli_from_args(&["-A", "0x1000", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.range.is_some());
        let range = config.range.unwrap();
        assert_eq!(range.low, 0x1000);
        // 原生 pmap 行为：只指定 low 时，high 默认等于 low（精确匹配）
        assert_eq!(range.high, Some(0x1000));
    }

    #[test]
    fn test_from_cli_rc_read() {
        let cli = cli_from_args(&["-c", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.rc_option, RcOption::Read);
    }

    #[test]
    fn test_from_cli_rc_read_from() {
        let cli = cli_from_args(&["-C", "/tmp/pmaprc", "1234"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(
            config.rc_option,
            RcOption::ReadFrom("/tmp/pmaprc".to_string())
        );
    }

    #[test]
    fn test_from_cli_rc_create() {
        let cli = cli_from_args(&["-n"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.rc_option, RcOption::Create);
    }

    #[test]
    fn test_from_cli_rc_create_to() {
        let cli = cli_from_args(&["-N", "/tmp/pmaprc"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(
            config.rc_option,
            RcOption::CreateTo("/tmp/pmaprc".to_string())
        );
    }

    #[test]
    fn test_from_cli_combined_options() {
        let cli = cli_from_args(&["-x", "-q", "-p", "-A", "0x1000", "1234", "5678"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.pids, vec![1234, 5678]);
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.quiet);
        assert!(config.show_path);
        assert!(config.range.is_some());
    }

    // ==================== Config::new() 测试 ====================

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert!(config.pids.is_empty());
        assert_eq!(config.format, DisplayFormat::Default);
    }

    // ==================== validate_pids() 测试 ====================

    #[test]
    fn test_validate_pids_valid() {
        let config = Config::new().with_pids(vec![1, 2, 3]);
        assert!(config.validate_pids().is_ok());
    }

    #[test]
    fn test_validate_pids_invalid_empty() {
        let config = Config::new();
        let result = config.validate_pids();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("至少需要指定一个进程 ID"));
    }

    #[test]
    fn test_validate_pids_invalid_negative() {
        let config = Config::new().with_pids(vec![-1]);
        let result = config.validate_pids();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("无效的进程 ID"));
    }

    #[test]
    fn test_validate_pids_invalid_zero() {
        let config = Config::new().with_pids(vec![0]);
        let result = config.validate_pids();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("无效的进程 ID"));
    }

    #[test]
    fn test_validate_pids_invalid() {
        // 综合测试：验证所有无效 PID 情况

        // 测试负数
        let config_negative = Config::new().with_pids(vec![-1, -5]);
        assert!(config_negative.validate_pids().is_err());

        // 测试零
        let config_zero = Config::new().with_pids(vec![0]);
        assert!(config_zero.validate_pids().is_err());

        // 测试混合（包含有效和无效）
        let config_mixed = Config::new().with_pids(vec![1, 0, 2]);
        assert!(config_mixed.validate_pids().is_err());

        // 测试空列表
        let config_empty = Config::new();
        assert!(config_empty.validate_pids().is_err());
    }

    // ==================== validate_range() 测试 ====================

    #[test]
    fn test_validate_range_valid() {
        let config = Config::new()
            .with_pids(vec![1])
            .with_range(Some(AddressRange::new(0x1000, Some(0x2000))));
        assert!(config.validate_range().is_ok());
    }

    #[test]
    fn test_validate_range_valid_no_high() {
        let config = Config::new()
            .with_pids(vec![1])
            .with_range(Some(AddressRange::new(0x1000, None)));
        assert!(config.validate_range().is_ok());
    }

    #[test]
    fn test_validate_range_invalid() {
        let config = Config::new()
            .with_pids(vec![1])
            .with_range(Some(AddressRange::new(0x2000, Some(0x1000))));
        let result = config.validate_range();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("无效的地址范围"));
    }

    // ==================== validate() 测试 ====================

    #[test]
    fn test_validate_complete() {
        let valid_config = Config::new().with_pids(vec![1, 2, 3]);
        assert!(valid_config.validate().is_ok());

        let invalid_config = Config::new();
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_validate_rc_create_no_pids() {
        let config = Config::new().with_rc_option(RcOption::Create);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_rc_create_with_pids_error() {
        let config = Config::new()
            .with_pids(vec![1234])
            .with_rc_option(RcOption::Create);
        let result = config.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("创建 RC 文件时不允许指定进程 ID"));
    }

    #[test]
    fn test_validate_rc_create_to_no_pids() {
        let config = Config::new().with_rc_option(RcOption::CreateTo("/tmp/pmaprc".to_string()));
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_rc_create_to_with_pids_error() {
        let config = Config::new()
            .with_pids(vec![1234])
            .with_rc_option(RcOption::CreateTo("/tmp/pmaprc".to_string()));
        let result = config.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("创建 RC 文件时不允许指定进程 ID"));
    }

    // ==================== ConfigBuilder 测试 ====================

    #[test]
    fn test_config_builder() {
        let config = ConfigBuilder::new()
            .add_pid(1)
            .add_pids(&[2, 3])
            .format(DisplayFormat::Extended)
            .show_path(true)
            .build()
            .expect("Failed to build config");

        assert_eq!(config.pids, vec![1, 2, 3]);
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
    }

    #[test]
    fn test_config_builder_validation() {
        let result = ConfigBuilder::new().format(DisplayFormat::Extended).build();

        assert!(result.is_err());
    }

    #[test]
    fn test_config_builder_unchecked() {
        let config = ConfigBuilder::new()
            .format(DisplayFormat::Extended)
            .build_unchecked();

        assert!(config.pids.is_empty());
        assert_eq!(config.format, DisplayFormat::Extended);
    }

    #[test]
    fn test_config_builder_with_range() {
        let config = ConfigBuilder::new()
            .pids(vec![1234])
            .range(0x1000, Some(0x2000))
            .build()
            .expect("Failed to build config");

        assert!(config.range.is_some());
        let range = config.range.unwrap();
        assert_eq!(range.low, 0x1000);
        assert_eq!(range.high, Some(0x2000));
    }

    #[test]
    fn test_config_builder_with_rc_option() {
        let config = ConfigBuilder::new()
            .rc_option(RcOption::Create)
            .build()
            .expect("Failed to build config");

        assert_eq!(config.rc_option, RcOption::Create);
    }

    #[test]
    fn test_config_builder_quiet() {
        let config = ConfigBuilder::new()
            .pids(vec![1234])
            .quiet(true)
            .build()
            .expect("Failed to build config");

        assert!(config.quiet);
    }
}
