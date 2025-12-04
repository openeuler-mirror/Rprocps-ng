//! 配置管理
//!
//! 本模块负责配置的构建、验证和管理。
//! 提供配置构建器和默认值设置。

use crate::types::Config;

/// 配置构建器
///
/// 提供便捷的链式调用方式来构建配置对象。
///
/// # 示例
///
/// ```
/// use tload::config::ConfigBuilder;
///
/// let config = ConfigBuilder::new()
///     .delay(1.0)
///     .scale(Some(5))
///     .build()
///     .unwrap();
///
/// assert_eq!(config.delay, 1.0);
/// assert_eq!(config.scale, Some(5));
/// ```
#[derive(Debug, Clone)]
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// 创建新的配置构建器
    ///
    /// 使用默认配置值初始化。
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new();
    /// ```
    pub fn new() -> Self {
        Self {
            config: Config::new(),
        }
    }

    /// 设置更新延迟（秒）
    ///
    /// # 参数
    ///
    /// - `delay`: 更新延迟，必须大于 0
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().delay(1.5);
    /// ```
    pub fn delay(mut self, delay: f64) -> Self {
        self.config.delay = delay;
        self
    }

    /// 设置垂直缩放比例
    ///
    /// # 参数
    ///
    /// - `scale`: 缩放比例（None 表示自动缩放）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().scale(Some(5));
    /// ```
    pub fn scale(mut self, scale: Option<u32>) -> Self {
        self.config.scale = scale;
        self
    }

    /// 设置 TTY 设备路径
    ///
    /// # 参数
    ///
    /// - `tty`: TTY 设备路径（None 表示使用标准输出）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().tty(Some("/dev/tty1".to_string()));
    /// ```
    pub fn tty(mut self, tty: Option<String>) -> Self {
        self.config.tty = tty;
        self
    }

    /// 构建配置对象
    ///
    /// 验证配置的有效性并返回最终的配置对象。
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 有效的配置对象
    /// - `Err(String)`: 配置无效，包含错误信息
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::config::ConfigBuilder;
    ///
    /// let config = ConfigBuilder::new()
    ///     .delay(1.0)
    ///     .build()
    ///     .unwrap();
    /// ```
    pub fn build(self) -> Result<Config, String> {
        self.config.validate()?;
        Ok(self.config)
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 配置验证辅助函数
impl Config {
    /// 验证延迟值是否有效
    ///
    /// # 参数
    ///
    /// - `delay`: 要验证的延迟值
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 延迟值有效
    /// - `Err(String)`: 延迟值无效
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::Config;
    ///
    /// assert!(Config::validate_delay(1.0).is_ok());
    /// assert!(Config::validate_delay(0.0).is_err());
    /// ```
    pub fn validate_delay(delay: f64) -> Result<(), String> {
        if delay <= 0.0 {
            return Err(format!(
                "Delay must be greater than 0, got {}",
                delay
            ));
        }
        if delay.is_nan() {
            return Err("Delay cannot be NaN (Not a Number)".to_string());
        }
        if delay.is_infinite() {
            return Err("Delay cannot be infinite".to_string());
        }
        Ok(())
    }

    /// 验证缩放值是否有效
    ///
    /// # 参数
    ///
    /// - `scale`: 要验证的缩放值（None 表示自动缩放，总是有效）
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 缩放值有效
    /// - `Err(String)`: 缩放值无效
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::Config;
    ///
    /// assert!(Config::validate_scale(Some(5)).is_ok());
    /// assert!(Config::validate_scale(None).is_ok());
    /// assert!(Config::validate_scale(Some(0)).is_err());
    /// ```
    pub fn validate_scale(scale: Option<u32>) -> Result<(), String> {
        if let Some(s) = scale {
            if s == 0 {
                return Err("Scale must be greater than 0".to_string());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ConfigBuilder 测试
    #[test]
    fn test_builder_new() {
        let builder = ConfigBuilder::new();
        assert_eq!(builder.config.delay, 2.0);
        assert_eq!(builder.config.scale, None);
        assert_eq!(builder.config.tty, None);
    }

    #[test]
    fn test_builder_delay() {
        let config = ConfigBuilder::new()
            .delay(1.5)
            .build()
            .unwrap();
        assert_eq!(config.delay, 1.5);
    }

    #[test]
    fn test_builder_scale() {
        let config = ConfigBuilder::new()
            .scale(Some(5))
            .build()
            .unwrap();
        assert_eq!(config.scale, Some(5));
    }

    #[test]
    fn test_builder_tty() {
        let config = ConfigBuilder::new()
            .tty(Some("/dev/tty1".to_string()))
            .build()
            .unwrap();
        assert_eq!(config.tty, Some("/dev/tty1".to_string()));
    }

    #[test]
    fn test_builder_chain() {
        let config = ConfigBuilder::new()
            .delay(1.0)
            .scale(Some(10))
            .tty(Some("/dev/tty2".to_string()))
            .build()
            .unwrap();
        
        assert_eq!(config.delay, 1.0);
        assert_eq!(config.scale, Some(10));
        assert_eq!(config.tty, Some("/dev/tty2".to_string()));
    }

    #[test]
    fn test_builder_default() {
        let builder = ConfigBuilder::default();
        assert_eq!(builder.config.delay, 2.0);
    }

    // 验证函数测试
    #[test]
    fn test_validate_delay_valid() {
        assert!(Config::validate_delay(1.0).is_ok());
        assert!(Config::validate_delay(0.1).is_ok());
        assert!(Config::validate_delay(100.0).is_ok());
    }

    #[test]
    fn test_validate_delay_invalid_zero() {
        let result = Config::validate_delay(0.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_validate_delay_invalid_negative() {
        let result = Config::validate_delay(-1.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_validate_delay_invalid_nan() {
        let result = Config::validate_delay(f64::NAN);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("NaN"));
    }

    #[test]
    fn test_validate_delay_invalid_infinite() {
        let result = Config::validate_delay(f64::INFINITY);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("infinite"));
    }

    #[test]
    fn test_validate_scale_valid() {
        assert!(Config::validate_scale(Some(1)).is_ok());
        assert!(Config::validate_scale(Some(5)).is_ok());
        assert!(Config::validate_scale(Some(100)).is_ok());
        assert!(Config::validate_scale(None).is_ok());
    }

    #[test]
    fn test_validate_scale_invalid_zero() {
        let result = Config::validate_scale(Some(0));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    // 构建验证测试
    #[test]
    fn test_build_valid() {
        let result = ConfigBuilder::new()
            .delay(1.0)
            .scale(Some(5))
            .build();
        assert!(result.is_ok());
    }

    #[test]
    fn test_build_invalid_delay() {
        let result = ConfigBuilder::new()
            .delay(0.0)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_build_invalid_scale() {
        let result = ConfigBuilder::new()
            .scale(Some(0))
            .build();
        assert!(result.is_err());
    }
}