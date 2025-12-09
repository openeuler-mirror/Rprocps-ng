//! sysctl 输出格式化模块
//!
//! 本模块负责将内核参数格式化为用户可读的输出。
//! 支持多种输出模式：标准模式、仅名称、仅值和二进制模式。

use crate::error::SysctlError;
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

    /// 格式化单个参数（处理多行值）
    ///
    /// 对于多行值的参数，为每一行输出一个 `name = value` 条目。
    /// 这与 procps-ng sysctl 的行为一致。
    ///
    /// # 参数
    ///
    /// * `param` - 要格式化的内核参数
    ///
    /// # 返回
    ///
    /// 格式化后的字符串，多行值会产生多行输出
    pub fn format_param_multiline(&self, param: &SysctlParam) -> String {
        // 检查值是否包含换行符
        if !param.value.contains('\n') {
            return self.format_param(param);
        }

        // 对于多行值，为每一行生成一个条目
        match self.output_mode {
            OutputMode::Standard => {
                param
                    .value
                    .split('\n')
                    .map(|line| format!("{} = {}", param.name, line))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            OutputMode::NamesOnly => {
                // 每行都输出参数名
                param
                    .value
                    .split('\n')
                    .map(|_| param.name.clone())
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            OutputMode::ValuesOnly => {
                // 每行输出值
                param.value.clone()
            }
            OutputMode::Binary => param.value.clone(),
        }
    }

    /// 格式化多个参数
    ///
    /// 按参数名排序后逐个格式化，每个参数占一行。
    /// 对于多行值的参数，为每一行输出一个条目（与 procps-ng sysctl 行为一致）。
    /// Binary 模式下不添加换行符。
    ///
    /// # 参数
    ///
    /// * `params` - 要格式化的内核参数切片
    ///
    /// # 返回
    ///
    /// 格式化后的字符串，每个参数占一行（Binary 模式除外）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::formatter::SysctlFormatter;
    /// use sysctl::types::{OutputMode, SysctlParam};
    ///
    /// let params = vec![
    ///     SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
    ///     SysctlParam::from_name("kernel.hostname").with_value("myhost"),
    /// ];
    ///
    /// let formatter = SysctlFormatter::new(OutputMode::Standard);
    /// let output = formatter.format_params(&params);
    /// // 输出按参数名排序：
    /// // kernel.hostname = myhost
    /// // net.ipv4.ip_forward = 1
    /// ```
    pub fn format_params(&self, params: &[SysctlParam]) -> String {
        if params.is_empty() {
            return String::new();
        }

        // 按参数名排序
        let mut sorted_params: Vec<&SysctlParam> = params.iter().collect();
        sorted_params.sort_by(|a, b| a.name.cmp(&b.name));

        // 根据输出模式决定分隔符
        let separator = if self.output_mode.is_binary() { "" } else { "\n" };

        sorted_params
            .iter()
            .map(|param| self.format_param_multiline(param))
            .collect::<Vec<_>>()
            .join(separator)
    }

    /// 格式化错误消息
    ///
    /// 将 `SysctlError` 格式化为与上游 procps-ng sysctl 一致的错误消息。
    ///
    /// # 参数
    ///
    /// * `error` - 要格式化的错误
    ///
    /// # 返回
    ///
    /// 格式化后的错误消息字符串
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::formatter::SysctlFormatter;
    /// use sysctl::error::SysctlError;
    /// use sysctl::types::OutputMode;
    ///
    /// let formatter = SysctlFormatter::new(OutputMode::Standard);
    ///
    /// // NotFound 错误
    /// let err = SysctlError::NotFound { key: "kernel.nonexistent".to_string() };
    /// assert_eq!(
    ///     formatter.format_error(&err),
    ///     "sysctl: cannot stat /proc/sys/kernel/nonexistent: No such file or directory"
    /// );
    ///
    /// // PermissionDenied 错误
    /// let err = SysctlError::PermissionDenied { key: "kernel.hostname".to_string() };
    /// assert_eq!(
    ///     formatter.format_error(&err),
    ///     "sysctl: permission denied on key 'kernel.hostname'"
    /// );
    /// ```
    pub fn format_error(&self, error: &SysctlError) -> String {
        error.to_string()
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
    use crate::error::SysctlError;
    use std::io;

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

    // ==================== format_params 测试 ====================

    #[test]
    fn test_format_params_empty() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let params: Vec<SysctlParam> = vec![];
        assert_eq!(formatter.format_params(&params), "");
    }

    #[test]
    fn test_format_params_single() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let params = vec![SysctlParam::from_name("kernel.hostname").with_value("myhost")];
        assert_eq!(formatter.format_params(&params), "kernel.hostname = myhost");
    }

    #[test]
    fn test_format_params_sorted_by_name() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let params = vec![
            SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
            SysctlParam::from_name("kernel.hostname").with_value("myhost"),
            SysctlParam::from_name("fs.file-max").with_value("100000"),
        ];
        let output = formatter.format_params(&params);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "fs.file-max = 100000");
        assert_eq!(lines[1], "kernel.hostname = myhost");
        assert_eq!(lines[2], "net.ipv4.ip_forward = 1");
    }

    #[test]
    fn test_format_params_names_only_mode() {
        let formatter = SysctlFormatter::new(OutputMode::NamesOnly);
        let params = vec![
            SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
            SysctlParam::from_name("kernel.hostname").with_value("myhost"),
        ];
        let output = formatter.format_params(&params);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "kernel.hostname");
        assert_eq!(lines[1], "net.ipv4.ip_forward");
    }

    #[test]
    fn test_format_params_values_only_mode() {
        let formatter = SysctlFormatter::new(OutputMode::ValuesOnly);
        let params = vec![
            SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
            SysctlParam::from_name("kernel.hostname").with_value("myhost"),
        ];
        let output = formatter.format_params(&params);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2);
        // 按名称排序后：kernel.hostname 在前，net.ipv4.ip_forward 在后
        assert_eq!(lines[0], "myhost");
        assert_eq!(lines[1], "1");
    }

    #[test]
    fn test_format_params_binary_mode_no_newlines() {
        let formatter = SysctlFormatter::new(OutputMode::Binary);
        let params = vec![
            SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
            SysctlParam::from_name("kernel.hostname").with_value("myhost"),
        ];
        let output = formatter.format_params(&params);
        // Binary 模式不添加换行符
        assert!(!output.contains('\n'));
        // 按名称排序后：kernel.hostname (myhost) 在前，net.ipv4.ip_forward (1) 在后
        assert_eq!(output, "myhost1");
    }

    #[test]
    fn test_format_params_preserves_original_order() {
        // 验证原始切片不被修改（通过引用排序）
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let params = vec![
            SysctlParam::from_name("z.param").with_value("z"),
            SysctlParam::from_name("a.param").with_value("a"),
        ];
        let output = formatter.format_params(&params);
        let lines: Vec<&str> = output.lines().collect();
        // 输出应该是排序后的
        assert_eq!(lines[0], "a.param = a");
        assert_eq!(lines[1], "z.param = z");
        // 原始 params 顺序不变（这里只是验证函数不会 panic）
        assert_eq!(params[0].name, "z.param");
        assert_eq!(params[1].name, "a.param");
    }

    #[test]
    fn test_format_params_nested_names() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let params = vec![
            SysctlParam::from_name("net.ipv4.conf.all.forwarding").with_value("1"),
            SysctlParam::from_name("net.ipv4.conf.default.forwarding").with_value("0"),
            SysctlParam::from_name("net.ipv4.ip_forward").with_value("1"),
        ];
        let output = formatter.format_params(&params);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 3);
        // 按字典序排序
        assert_eq!(lines[0], "net.ipv4.conf.all.forwarding = 1");
        assert_eq!(lines[1], "net.ipv4.conf.default.forwarding = 0");
        assert_eq!(lines[2], "net.ipv4.ip_forward = 1");
    }

    // ==================== format_error 测试 ====================

    #[test]
    fn test_format_error_not_found() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::NotFound {
            key: "kernel.nonexistent".to_string(),
        };
        assert_eq!(
            formatter.format_error(&err),
            "sysctl: cannot stat /proc/sys/kernel/nonexistent: No such file or directory"
        );
    }

    #[test]
    fn test_format_error_not_found_nested() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::NotFound {
            key: "net.ipv4.nonexistent".to_string(),
        };
        assert_eq!(
            formatter.format_error(&err),
            "sysctl: cannot stat /proc/sys/net/ipv4/nonexistent: No such file or directory"
        );
    }

    #[test]
    fn test_format_error_permission_denied() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::PermissionDenied {
            key: "kernel.hostname".to_string(),
        };
        assert_eq!(
            formatter.format_error(&err),
            "sysctl: permission denied on key 'kernel.hostname'"
        );
    }

    #[test]
    fn test_format_error_read_only() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::ReadOnly {
            key: "kernel.ostype".to_string(),
        };
        assert_eq!(
            formatter.format_error(&err),
            "sysctl: setting key \"kernel.ostype\": Read-only file system"
        );
    }

    #[test]
    fn test_format_error_invalid_value() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::InvalidValue {
            key: "net.ipv4.ip_forward".to_string(),
            message: "Invalid argument".to_string(),
        };
        assert_eq!(
            formatter.format_error(&err),
            "sysctl: setting key \"net.ipv4.ip_forward\": Invalid argument"
        );
    }

    #[test]
    fn test_format_error_parse() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let err = SysctlError::Parse {
            message: "invalid format".to_string(),
        };
        assert_eq!(formatter.format_error(&err), "sysctl: invalid format");
    }

    #[test]
    fn test_format_error_io() {
        let formatter = SysctlFormatter::new(OutputMode::Standard);
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SysctlError::Io(io_err);
        let output = formatter.format_error(&err);
        assert!(output.starts_with("sysctl:"));
        assert!(output.contains("file not found"));
    }

    #[test]
    fn test_format_error_independent_of_output_mode() {
        // 错误格式化不受输出模式影响
        let err = SysctlError::NotFound {
            key: "kernel.test".to_string(),
        };
        let expected = "sysctl: cannot stat /proc/sys/kernel/test: No such file or directory";

        let formatter_standard = SysctlFormatter::new(OutputMode::Standard);
        let formatter_names = SysctlFormatter::new(OutputMode::NamesOnly);
        let formatter_values = SysctlFormatter::new(OutputMode::ValuesOnly);
        let formatter_binary = SysctlFormatter::new(OutputMode::Binary);

        assert_eq!(formatter_standard.format_error(&err), expected);
        assert_eq!(formatter_names.format_error(&err), expected);
        assert_eq!(formatter_values.format_error(&err), expected);
        assert_eq!(formatter_binary.format_error(&err), expected);
    }
}
