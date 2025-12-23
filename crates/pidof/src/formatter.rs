//! 输出格式化模块
//!
//! 负责将匹配结果格式化为输出字符串。
//!
//! # 概述
//!
//! 本模块提供 [`OutputFormatter`] 结构体，用于将 PID 列表格式化为输出字符串，
//! 并处理静默模式下的输出抑制。
//!
//! # 示例
//!
//! ```rust
//! use pidof::formatter::OutputFormatter;
//! use pidof::config::Config;
//!
//! let formatter = OutputFormatter::new();
//! let config = Config::default();
//! let pids = vec![1234, 5678];
//!
//! // 格式化 PID 列表
//! let output = formatter.format(&pids, &config);
//! assert_eq!(output, "1234 5678");
//! ```

use crate::config::Config;

/// 输出格式化器
///
/// 负责将 PID 列表格式化为输出字符串，并处理静默模式。
///
/// # 功能
///
/// - 使用配置的分隔符连接 PID 列表
/// - 在静默模式下抑制输出
/// - 空列表不产生输出
///
/// # 示例
///
/// ```rust
/// use pidof::formatter::OutputFormatter;
/// use pidof::config::Config;
///
/// let formatter = OutputFormatter::new();
/// let config = Config::default();
///
/// // 格式化多个 PID
/// let output = formatter.format(&[1234, 5678], &config);
/// assert_eq!(output, "1234 5678");
///
/// // 使用自定义分隔符
/// let mut custom_config = Config::default();
/// custom_config.separator = ",".to_string();
/// let output = formatter.format(&[1234, 5678], &custom_config);
/// assert_eq!(output, "1234,5678");
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct OutputFormatter;

impl OutputFormatter {
    /// 创建新的格式化器
    ///
    /// # 返回值
    ///
    /// 返回一个新的 `OutputFormatter` 实例。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::formatter::OutputFormatter;
    ///
    /// let formatter = OutputFormatter::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 格式化 PID 列表
    ///
    /// 将 PID 列表转换为使用配置分隔符连接的字符串。
    ///
    /// # 参数
    ///
    /// - `pids`: 要格式化的 PID 列表
    /// - `config`: 运行时配置，包含分隔符设置
    ///
    /// # 返回值
    ///
    /// 返回格式化后的字符串。如果 PID 列表为空，返回空字符串。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::formatter::OutputFormatter;
    /// use pidof::config::Config;
    ///
    /// let formatter = OutputFormatter::new();
    /// let config = Config::default();
    ///
    /// // 默认分隔符（空格）
    /// assert_eq!(formatter.format(&[1, 2, 3], &config), "1 2 3");
    ///
    /// // 自定义分隔符
    /// let mut config = Config::default();
    /// config.separator = ",".to_string();
    /// assert_eq!(formatter.format(&[1, 2, 3], &config), "1,2,3");
    ///
    /// // 空列表
    /// assert_eq!(formatter.format(&[], &config), "");
    /// ```
    pub fn format(&self, pids: &[i32], config: &Config) -> String {
        pids.iter()
            .map(|pid| pid.to_string())
            .collect::<Vec<_>>()
            .join(&config.separator)
    }

    /// 输出 PID 列表
    ///
    /// 将 PID 列表格式化并输出到标准输出。在静默模式下不产生任何输出。
    ///
    /// # 参数
    ///
    /// - `pids`: 要输出的 PID 列表
    /// - `config`: 运行时配置，包含静默模式和分隔符设置
    ///
    /// # 行为
    ///
    /// - 如果 `config.quiet` 为 `true`，不输出任何内容
    /// - 如果 `pids` 为空，不输出任何内容
    /// - 否则，输出格式化后的 PID 列表（带换行符）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::formatter::OutputFormatter;
    /// use pidof::config::Config;
    ///
    /// let formatter = OutputFormatter::new();
    /// let config = Config::default();
    ///
    /// // 正常输出
    /// formatter.print(&[1234, 5678], &config);
    /// // 输出: "1234 5678\n"
    ///
    /// // 静默模式
    /// let mut quiet_config = Config::default();
    /// quiet_config.quiet = true;
    /// formatter.print(&[1234, 5678], &quiet_config);
    /// // 无输出
    /// ```
    pub fn print(&self, pids: &[i32], config: &Config) {
        if config.quiet {
            return;
        }

        if !pids.is_empty() {
            println!("{}", self.format(pids, config));
        }
    }
}

/// 打印 PID 列表（便捷函数）
///
/// 这是一个模块级便捷函数，等同于创建 `OutputFormatter` 并调用 `print` 方法。
///
/// # 参数
///
/// - `pids`: 要输出的 PID 列表
/// - `config`: 运行时配置
///
/// # 示例
///
/// ```rust
/// use pidof::formatter::print_pids;
/// use pidof::config::Config;
///
/// let config = Config::default();
/// print_pids(&[1234, 5678], &config);
/// ```
pub fn print_pids(pids: &[i32], config: &Config) {
    OutputFormatter::new().print(pids, config);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// 创建测试用的默认配置
    fn default_config() -> Config {
        Config {
            programs: vec![],
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            lightweight: false,
            separator: " ".to_string(),
            help: false,
            version: false,
        }
    }

    /// 创建带自定义分隔符的配置
    fn config_with_separator(sep: &str) -> Config {
        let mut config = default_config();
        config.separator = sep.to_string();
        config
    }

    /// 创建静默模式配置
    fn quiet_config() -> Config {
        let mut config = default_config();
        config.quiet = true;
        config
    }

    // ==================== OutputFormatter::new 测试 ====================

    #[test]
    fn test_formatter_new() {
        let formatter = OutputFormatter::new();
        // 验证可以创建实例
        let _ = format!("{:?}", formatter);
    }

    #[test]
    fn test_formatter_default() {
        let formatter = OutputFormatter::default();
        let _ = format!("{:?}", formatter);
    }

    #[test]
    fn test_formatter_clone() {
        let formatter = OutputFormatter::new();
        let cloned = formatter;
        let _ = format!("{:?}", cloned);
    }

    // ==================== OutputFormatter::format 测试 ====================

    #[test]
    fn test_format_empty_pids() {
        let formatter = OutputFormatter::new();
        let config = default_config();
        let result = formatter.format(&[], &config);
        assert_eq!(result, "");
    }

    #[test]
    fn test_format_single_pid() {
        let formatter = OutputFormatter::new();
        let config = default_config();
        let result = formatter.format(&[1234], &config);
        assert_eq!(result, "1234");
    }

    #[test]
    fn test_format_multiple_pids_default_separator() {
        let formatter = OutputFormatter::new();
        let config = default_config();
        let result = formatter.format(&[1234, 5678, 9012], &config);
        assert_eq!(result, "1234 5678 9012");
    }

    #[test]
    fn test_format_custom_separator_comma() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator(",");
        let result = formatter.format(&[1234, 5678, 9012], &config);
        assert_eq!(result, "1234,5678,9012");
    }

    #[test]
    fn test_format_custom_separator_newline() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator("\n");
        let result = formatter.format(&[1234, 5678], &config);
        assert_eq!(result, "1234\n5678");
    }

    #[test]
    fn test_format_custom_separator_tab() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator("\t");
        let result = formatter.format(&[1, 2, 3], &config);
        assert_eq!(result, "1\t2\t3");
    }

    #[test]
    fn test_format_custom_separator_multi_char() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator(" | ");
        let result = formatter.format(&[1, 2, 3], &config);
        assert_eq!(result, "1 | 2 | 3");
    }

    #[test]
    fn test_format_custom_separator_empty() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator("");
        let result = formatter.format(&[1, 2, 3], &config);
        assert_eq!(result, "123");
    }

    // ==================== OutputFormatter::print 测试 ====================

    #[test]
    fn test_print_normal_mode() {
        let formatter = OutputFormatter::new();
        let config = default_config();
        // 这个测试只是确保不会 panic
        formatter.print(&[1234, 5678], &config);
    }

    #[test]
    fn test_print_quiet_mode_no_output() {
        let formatter = OutputFormatter::new();
        let config = quiet_config();
        // 静默模式下不应该有输出（不会 panic）
        formatter.print(&[1234, 5678], &config);
    }

    #[test]
    fn test_print_empty_pids_no_output() {
        let formatter = OutputFormatter::new();
        let config = default_config();
        // 空列表不应该有输出（不会 panic）
        formatter.print(&[], &config);
    }

    #[test]
    fn test_print_custom_separator() {
        let formatter = OutputFormatter::new();
        let config = config_with_separator(",");
        // 确保自定义分隔符不会导致 panic
        formatter.print(&[1, 2, 3], &config);
    }

    // ==================== print_pids 便捷函数测试 ====================

    #[test]
    fn test_print_pids_function() {
        let config = default_config();
        // 确保便捷函数不会 panic
        print_pids(&[1234, 5678], &config);
    }

    #[test]
    fn test_print_pids_quiet_mode() {
        let config = quiet_config();
        // 静默模式下不应该有输出
        print_pids(&[1234, 5678], &config);
    }

    #[test]
    fn test_print_pids_empty() {
        let config = default_config();
        // 空列表不应该有输出
        print_pids(&[], &config);
    }

    // ==================== Property 6: 静默模式行为 ====================
    // 验证: 对于任意启用静默模式（-q）的查找，不应该有任何标准输出

    #[test]
    fn test_property_quiet_mode_no_output() {
        let formatter = OutputFormatter::new();
        let config = quiet_config();

        // 无论 PID 列表内容如何，静默模式下都不应该产生输出
        // 这里我们只能验证不会 panic，实际输出验证需要捕获 stdout
        formatter.print(&[], &config);
        formatter.print(&[1], &config);
        formatter.print(&[1, 2, 3, 4, 5], &config);
        formatter.print(&[i32::MAX], &config);
    }

    // ==================== Property 11: 自定义分隔符 ====================
    // 验证: 对于任意指定了 -S 选项的查找，输出的 PID 之间应该使用指定的分隔符

    #[test]
    fn test_property_custom_separator() {
        let formatter = OutputFormatter::new();

        // 测试各种分隔符
        let separators = vec![" ", ",", "\n", "\t", "|", " | ", ""];
        let pids = vec![1, 2, 3];

        for sep in separators {
            let config = config_with_separator(sep);
            let result = formatter.format(&pids, &config);
            let expected = pids
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(sep);
            assert_eq!(result, expected, "分隔符 {:?} 测试失败", sep);
        }
    }

    #[test]
    fn test_property_default_separator_is_space() {
        let formatter = OutputFormatter::new();
        let config = default_config();

        // 默认分隔符应该是空格
        assert_eq!(config.separator, " ");

        let result = formatter.format(&[1, 2, 3], &config);
        assert_eq!(result, "1 2 3");
    }
}
