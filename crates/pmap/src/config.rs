//! 配置管理模块
//!
//! 提供配置的构建、验证和管理功能。

use crate::types::{AddressRange, Config};
use anyhow::{anyhow, Result};

impl Config {
    /// 验证配置的有效性
    ///
    /// 检查所有配置项是否有效，包括：
    /// - PID 列表不为空且所有 PID 有效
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
        if matches!(
            self.rc_option,
            crate::types::RcOption::Create | crate::types::RcOption::CreateTo(_)
        ) {
            if !self.pids.is_empty() {
                return Err(anyhow!(
                    "创建 RC 文件时不允许指定进程 ID（-n 和 -N 选项不接受 PID 参数）"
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
            return Err(anyhow!("至少需要指定一个进程 ID"));
        }

        for &pid in &self.pids {
            if pid <= 0 {
                return Err(anyhow!("无效的进程 ID: {}（必须是正数）", pid));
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
                    return Err(anyhow!(
                        "无效的地址范围: 起始地址 0x{:x} 大于结束地址 0x{:x}",
                        range.low,
                        high
                    ));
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
    pub fn format(mut self, format: crate::types::DisplayFormat) -> Self {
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
    pub fn rc_option(mut self, rc_option: crate::types::RcOption) -> Self {
        self.config.rc_option = rc_option;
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
    use crate::types::DisplayFormat;

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert!(config.pids.is_empty());
        assert_eq!(config.format, DisplayFormat::Default);
    }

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

    #[test]
    fn test_validate_complete() {
        let valid_config = Config::new().with_pids(vec![1, 2, 3]);
        assert!(valid_config.validate().is_ok());

        let invalid_config = Config::new();
        assert!(invalid_config.validate().is_err());
    }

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
}
