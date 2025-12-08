//! sysctl 输出格式化模块
//!
//! 本模块负责将内核参数格式化为用户可读的输出。
//! 支持多种输出模式：标准模式、仅名称、仅值和二进制模式。

use crate::types::{OutputMode, SysctlParam};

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

    /// 格式化单个参数
    ///
    /// 根据当前输出模式格式化参数：
    /// - Standard 模式: "name = value"
    /// - NamesOnly 模式: "name"
    /// - ValuesOnly 模式: "value"
    /// - Binary 模式: "value"（无换行）
    ///
    /// # 参数
    ///
    /// * `param` - 要格式化的内核参数
    ///
    /// # 返回
    ///
    /// 格式化后的字符串
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::formatter::SysctlFormatter;
    /// use sysctl::types::{OutputMode, SysctlParam};
    ///
    /// let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
    ///
    /// // Standard 模式
    /// let formatter = SysctlFormatter::new(OutputMode::Standard);
    /// assert_eq!(formatter.format_param(&param), "kernel.hostname = myhost");
    ///
    /// // NamesOnly 模式
    /// let formatter = SysctlFormatter::new(OutputMode::NamesOnly);
    /// assert_eq!(formatter.format_param(&param), "kernel.hostname");
    ///
    /// // ValuesOnly 模式
    /// let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
    /// assert_eq!(formatter.format_param(&param), "myhost");
    /// ```
    pub fn format_param(&self, param: &SysctlParam) -> String {
        match self.output_mode {
            OutputMode::Standard => format!("{} = {}", param.name, param.value),
            OutputMode::NamesOnly => param.name.clone(),
            OutputMode::ValuesOnly => param.value.clone(),
            OutputMode::Binary => param.value.clone(),
        }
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

    // ==================== format_param 测试 ====================

    #[test]
    fn test_format_param_standard_mode() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
        assert_eq!(formatter.format_param(&param), "kernel.hostname = myhost");
    }

    #[test]
    fn test_format_param_names_only_mode() {
        let formatter = SysctlFormatter::new(OutputMode::NamesOnly);
        let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
        assert_eq!(formatter.format_param(&param), "kernel.hostname");
    }

    #[test]
    fn test_format_param_values_only_mode() {
        let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
        let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
        assert_eq!(formatter.format_param(&param), "myhost");
    }

    #[test]
    fn test_format_param_binary_mode() {
        let formatter = SysctlFormatter::new(OutputMode::Binary);
        let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
        // Binary 模式输出值，不添加换行符（换行符由调用者控制）
        assert_eq!(formatter.format_param(&param), "myhost");
    }

    #[test]
    fn test_format_param_empty_value() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("kernel.hostname");
        assert_eq!(formatter.format_param(&param), "kernel.hostname = ");
    }

    #[test]
    fn test_format_param_nested_name() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("net.ipv4.ip_forward").with_value("1");
        assert_eq!(formatter.format_param(&param), "net.ipv4.ip_forward = 1");
    }

    #[test]
    fn test_format_param_value_with_spaces() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("kernel.version").with_value("Linux version 5.15.0");
        assert_eq!(
            formatter.format_param(&param),
            "kernel.version = Linux version 5.15.0"
        );
    }

    #[test]
    fn test_format_param_value_with_tabs() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("kernel.osrelease").with_value("5.15.0\t5.15.1");
        assert_eq!(
            formatter.format_param(&param),
            "kernel.osrelease = 5.15.0\t5.15.1"
        );
    }

    #[test]
    fn test_format_param_numeric_value() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let param = SysctlParam::from_name("net.ipv4.ip_forward").with_value("0");
        assert_eq!(formatter.format_param(&param), "net.ipv4.ip_forward = 0");
    }

    #[test]
    fn test_format_param_values_only_preserves_whitespace() {
        let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
        let param = SysctlParam::from_name("kernel.test").with_value("  value with spaces  ");
        assert_eq!(formatter.format_param(&param), "  value with spaces  ");
    }
}
