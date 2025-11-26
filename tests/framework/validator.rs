//! 输出验证器
//!
//! 提供验证输出一致性的接口和实现

use std::fmt;

/// 验证错误
#[derive(Debug, Clone)]
pub enum ValidationError {
    /// 输出不匹配
    OutputMismatch {
        field: String,
        expected: String,
        actual: String,
    },
    /// 格式错误
    FormatError { message: String },
    /// 解析错误
    ParseError { message: String },
    /// 其他错误
    Other(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::OutputMismatch {
                field,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "Field '{field}' mismatch: expected '{expected}', got '{actual}'"
                )
            }
            ValidationError::FormatError { message } => {
                write!(f, "Format error: {message}")
            }
            ValidationError::ParseError { message } => {
                write!(f, "Parse error: {message}")
            }
            ValidationError::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for ValidationError {}

/// 验证结果
pub type ValidationResult = Result<(), ValidationError>;

/// 输出验证器 trait
pub trait OutputValidator: Send + Sync {
    /// 验证两个输出是否一致
    fn validate(&self, native: &str, rust: &str) -> ValidationResult;

    /// 获取验证器名称
    fn name(&self) -> &str {
        "OutputValidator"
    }
}

/// 基本验证器 - 简单的字符串对比
#[derive(Debug, Clone)]
pub struct BasicValidator;

impl BasicValidator {
    pub fn new() -> Self {
        Self
    }
}

impl Default for BasicValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputValidator for BasicValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        if native == rust {
            Ok(())
        } else {
            Err(ValidationError::OutputMismatch {
                field: "output".to_string(),
                expected: native.to_string(),
                actual: rust.to_string(),
            })
        }
    }

    fn name(&self) -> &str {
        "BasicValidator"
    }
}

/// 行级验证器 - 逐行对比
#[derive(Debug, Clone)]
pub struct LineValidator {
    pub ignore_empty_lines: bool,
    pub trim_lines: bool,
}

impl LineValidator {
    pub fn new() -> Self {
        Self {
            ignore_empty_lines: false,
            trim_lines: false,
        }
    }

    pub fn ignore_empty_lines(mut self, ignore: bool) -> Self {
        self.ignore_empty_lines = ignore;
        self
    }

    pub fn trim_lines(mut self, trim: bool) -> Self {
        self.trim_lines = trim;
        self
    }

    fn process_line(&self, line: &str) -> Option<String> {
        let line = if self.trim_lines { line.trim() } else { line };

        if self.ignore_empty_lines && line.is_empty() {
            None
        } else {
            Some(line.to_string())
        }
    }
}

impl Default for LineValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputValidator for LineValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        let native_lines: Vec<String> = native
            .lines()
            .filter_map(|line| self.process_line(line))
            .collect();

        let rust_lines: Vec<String> = rust
            .lines()
            .filter_map(|line| self.process_line(line))
            .collect();

        if native_lines.len() != rust_lines.len() {
            return Err(ValidationError::FormatError {
                message: format!(
                    "Line count mismatch: native={}, rust={}",
                    native_lines.len(),
                    rust_lines.len()
                ),
            });
        }

        for (i, (native_line, rust_line)) in native_lines.iter().zip(rust_lines.iter()).enumerate()
        {
            if native_line != rust_line {
                return Err(ValidationError::OutputMismatch {
                    field: format!("line {}", i + 1),
                    expected: native_line.clone(),
                    actual: rust_line.clone(),
                });
            }
        }

        Ok(())
    }

    fn name(&self) -> &str {
        "LineValidator"
    }
}

/// 正则表达式验证器 - 使用正则表达式匹配
#[derive(Debug, Clone)]
pub struct RegexValidator {
    pub pattern: String,
}

impl RegexValidator {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
        }
    }
}

impl OutputValidator for RegexValidator {
    fn validate(&self, _native: &str, rust: &str) -> ValidationResult {
        // 简单实现：检查 rust 输出是否包含模式
        // 实际使用时应该使用 regex crate
        if rust.contains(&self.pattern) {
            Ok(())
        } else {
            Err(ValidationError::FormatError {
                message: format!("Output does not match pattern: {}", self.pattern),
            })
        }
    }

    fn name(&self) -> &str {
        "RegexValidator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_validator_identical() {
        let validator = BasicValidator::new();
        assert!(validator.validate("hello", "hello").is_ok());
    }

    #[test]
    fn test_basic_validator_different() {
        let validator = BasicValidator::new();
        assert!(validator.validate("hello", "world").is_err());
    }

    #[test]
    fn test_line_validator() {
        let validator = LineValidator::new();
        assert!(validator.validate("line1\nline2", "line1\nline2").is_ok());
        assert!(validator.validate("line1\nline2", "line1\nline3").is_err());
    }

    #[test]
    fn test_line_validator_trim() {
        let validator = LineValidator::new().trim_lines(true);
        assert!(validator
            .validate("line1  \n  line2", "line1\nline2")
            .is_ok());
    }

    #[test]
    fn test_line_validator_ignore_empty() {
        let validator = LineValidator::new().ignore_empty_lines(true);
        assert!(validator.validate("line1\n\nline2", "line1\nline2").is_ok());
    }
}
