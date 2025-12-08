//! sysctl 输出格式化模块
//!
//! 本模块负责将内核参数格式化为用户可读的输出。
//! 支持多种输出模式：标准模式、仅名称、仅值和二进制模式。

use crate::types::OutputMode;

/// Sysctl 输出格式化器
///
/// 负责将 `SysctlParam` 格式化为不同的输出格式。
///
/// # 示例
///
/// ```rust
/// use sysctl::formatter::SysctlFormatter;
/// use sysctl::types::{OutputMode, SysctlParam};
///
/// // 创建标准模式格式化器
/// let formatter = SysctlFormatter::new(OutputMode::Standard);
///
/// // 创建仅值模式格式化器
/// let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
/// ```
#[derive(Debug, Clone)]
pub struct SysctlFormatter {
    /// 输出模式
    output_mode: OutputMode,
}

impl SysctlFormatter {
    /// 创建一个新的 SysctlFormatter 实例
    ///
    /// # 参数
    ///
    /// * `output_mode` - 输出模式，决定输出格式
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::formatter::SysctlFormatter;
    /// use sysctl::types::OutputMode;
    ///
    /// let formatter = SysctlFormatter::new(OutputMode::Standard);
    /// ```
    pub fn new(output_mode: OutputMode) -> Self {
        Self { output_mode }
    }

    /// 获取当前输出模式
    ///
    /// # 返回
    ///
    /// 当前配置的输出模式
    pub fn output_mode(&self) -> OutputMode {
        self.output_mode
    }
}

impl Default for SysctlFormatter {
    fn default() -> Self {
        Self::new(OutputMode::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatter_new_standard() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        assert_eq!(formatter.output_mode(), OutputMode::Standard);
    }

    #[test]
    fn test_formatter_new_names_only() {
        let formatter = SysctlFormatter::new(OutputMode::NamesOnly);
        assert_eq!(formatter.output_mode(), OutputMode::NamesOnly);
    }

    #[test]
    fn test_formatter_new_values_only() {
        let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
        assert_eq!(formatter.output_mode(), OutputMode::ValuesOnly);
    }

    #[test]
    fn test_formatter_new_binary() {
        let formatter = SysctlFormatter::new(OutputMode::Binary);
        assert_eq!(formatter.output_mode(), OutputMode::Binary);
    }

    #[test]
    fn test_formatter_default() {
        let formatter = SysctlFormatter::default();
        assert_eq!(formatter.output_mode(), OutputMode::Standard);
    }

    #[test]
    fn test_formatter_clone() {
        let formatter = SysctlFormatter::new(OutputMode::NamesOnly);
        let cloned = formatter.clone();
        assert_eq!(formatter.output_mode(), cloned.output_mode());
    }

    #[test]
    fn test_formatter_debug() {
        let formatter = SysctlFormatter::new(OutputMode::Binary);
        let debug_str = format!("{:?}", formatter);
        assert!(debug_str.contains("SysctlFormatter"));
        assert!(debug_str.contains("Binary"));
    }
}
