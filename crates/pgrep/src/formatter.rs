//! 输出格式化
//!
//! 将匹配结果格式化为字符串输出。

use crate::types::{MatchResult, OutputFormat};

/// 输出格式化器
#[derive(Debug, Clone)]
pub struct PgrepFormatter {
    /// 输出格式
    format: OutputFormat,
    /// 输出分隔符
    delimiter: String,
}

impl PgrepFormatter {
    /// 创建新的格式化器
    pub fn new(format: OutputFormat, delimiter: String) -> Self {
        Self { format, delimiter }
    }

    /// 格式化匹配结果
    pub fn format(&self, results: &[MatchResult]) -> String {
        if results.is_empty() {
            return String::new();
        }

        let formatted: Vec<String> = results.iter().map(|r| self.format_single(r)).collect();

        formatted.join(&self.delimiter)
    }

    /// 格式化单个匹配结果
    fn format_single(&self, result: &MatchResult) -> String {
        match self.format {
            OutputFormat::PidOnly => result.pid.to_string(),
            OutputFormat::PidAndName => format!("{} {}", result.pid, result.name),
            OutputFormat::PidAndCommand => {
                // 如果命令行为空（内核线程），使用 [name] 格式
                if result.cmdline.is_empty() {
                    format!("{} [{}]", result.pid, result.name)
                } else {
                    format!("{} {}", result.pid, result.cmdline)
                }
            }
            OutputFormat::Count => result.pid.to_string(), // Count 模式下不应调用此方法
        }
    }

    /// 格式化计数结果
    pub fn format_count(&self, count: usize) -> String {
        count.to_string()
    }

    /// 获取输出格式
    pub fn format_type(&self) -> OutputFormat {
        self.format
    }

    /// 获取分隔符
    pub fn delimiter(&self) -> &str {
        &self.delimiter
    }
}

impl Default for PgrepFormatter {
    fn default() -> Self {
        Self {
            format: OutputFormat::PidOnly,
            delimiter: "\n".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_results() -> Vec<MatchResult> {
        vec![
            MatchResult {
                pid: 1234,
                name: "bash".to_string(),
                cmdline: "/bin/bash -l".to_string(),
                start_time: 1000000,
            },
            MatchResult {
                pid: 5678,
                name: "vim".to_string(),
                cmdline: "vim test.txt".to_string(),
                start_time: 2000000,
            },
        ]
    }

    // 测试 PgrepFormatter 结构创建
    #[test]
    fn test_formatter_new() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "\n".to_string());
        assert_eq!(formatter.format_type(), OutputFormat::PidOnly);
        assert_eq!(formatter.delimiter(), "\n");
    }

    #[test]
    fn test_formatter_default() {
        let formatter = PgrepFormatter::default();
        assert_eq!(formatter.format_type(), OutputFormat::PidOnly);
        assert_eq!(formatter.delimiter(), "\n");
    }

    // 测试 PidOnly 格式
    #[test]
    fn test_format_pid_only() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "\n".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234\n5678");
    }

    #[test]
    fn test_format_pid_only_single() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "\n".to_string());
        let results = vec![MatchResult {
            pid: 1234,
            name: "bash".to_string(),
            cmdline: "/bin/bash".to_string(),
            start_time: 1000000,
        }];
        let output = formatter.format(&results);
        assert_eq!(output, "1234");
    }

    // 测试 PidAndName 格式
    #[test]
    fn test_format_pid_and_name() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndName, "\n".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234 bash\n5678 vim");
    }

    // 测试 PidAndCommand 格式
    #[test]
    fn test_format_pid_and_command() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndCommand, "\n".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234 /bin/bash -l\n5678 vim test.txt");
    }

    // 测试空结果
    #[test]
    fn test_format_empty_results() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "\n".to_string());
        let results: Vec<MatchResult> = vec![];
        let output = formatter.format(&results);
        assert_eq!(output, "");
    }

    // 测试自定义分隔符
    #[test]
    fn test_format_custom_delimiter_comma() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, ",".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234,5678");
    }

    #[test]
    fn test_format_custom_delimiter_space() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, " ".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234 5678");
    }

    #[test]
    fn test_format_custom_delimiter_pipe() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "|".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234|5678");
    }

    #[test]
    fn test_format_pid_and_name_with_custom_delimiter() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndName, ", ".to_string());
        let results = create_test_results();
        let output = formatter.format(&results);
        assert_eq!(output, "1234 bash, 5678 vim");
    }

    // 测试 format_count 方法
    #[test]
    fn test_format_count_zero() {
        let formatter = PgrepFormatter::default();
        assert_eq!(formatter.format_count(0), "0");
    }

    #[test]
    fn test_format_count_positive() {
        let formatter = PgrepFormatter::default();
        assert_eq!(formatter.format_count(5), "5");
        assert_eq!(formatter.format_count(100), "100");
    }

    #[test]
    fn test_format_count_large_number() {
        let formatter = PgrepFormatter::default();
        assert_eq!(formatter.format_count(999999), "999999");
    }

    // 测试 Clone 和 Debug
    #[test]
    fn test_formatter_clone() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndName, ",".to_string());
        let cloned = formatter.clone();
        assert_eq!(cloned.format_type(), OutputFormat::PidAndName);
        assert_eq!(cloned.delimiter(), ",");
    }

    #[test]
    fn test_formatter_debug() {
        let formatter = PgrepFormatter::new(OutputFormat::PidOnly, "\n".to_string());
        let debug_str = format!("{:?}", formatter);
        assert!(debug_str.contains("PgrepFormatter"));
        assert!(debug_str.contains("PidOnly"));
    }

    // 测试特殊字符处理
    #[test]
    fn test_format_with_special_chars_in_cmdline() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndCommand, "\n".to_string());
        let results = vec![MatchResult {
            pid: 1234,
            name: "bash".to_string(),
            cmdline: "/bin/bash -c 'echo hello'".to_string(),
            start_time: 1000000,
        }];
        let output = formatter.format(&results);
        assert_eq!(output, "1234 /bin/bash -c 'echo hello'");
    }

    #[test]
    fn test_format_with_empty_cmdline() {
        // 内核线程没有命令行，应该显示 [name] 格式
        let formatter = PgrepFormatter::new(OutputFormat::PidAndCommand, "\n".to_string());
        let results = vec![MatchResult {
            pid: 1234,
            name: "kthreadd".to_string(),
            cmdline: "".to_string(),
            start_time: 1000000,
        }];
        let output = formatter.format(&results);
        assert_eq!(output, "1234 [kthreadd]");
    }

    #[test]
    fn test_format_with_empty_name() {
        let formatter = PgrepFormatter::new(OutputFormat::PidAndName, "\n".to_string());
        let results = vec![MatchResult {
            pid: 1234,
            name: "".to_string(),
            cmdline: "".to_string(),
            start_time: 1000000,
        }];
        let output = formatter.format(&results);
        assert_eq!(output, "1234 ");
    }
}
