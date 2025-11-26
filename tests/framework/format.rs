//! 格式验证器
//!
//! 验证输出的格式一致性，包括列对齐、表格结构、字段宽度等

use crate::framework::validator::{OutputValidator, ValidationError, ValidationResult};

/// 格式验证器
///
/// 验证输出的格式特征，如列对齐、空白字符、表格结构等
#[derive(Debug, Clone)]
pub struct FormatValidator {
    /// 是否验证列对齐
    pub check_alignment: bool,
    /// 是否验证空白字符数量
    pub check_whitespace: bool,
    /// 是否验证表格结构
    pub check_table_structure: bool,
    /// 允许的空白字符差异
    pub whitespace_tolerance: usize,
}

impl FormatValidator {
    /// 创建新的格式验证器
    pub fn new() -> Self {
        Self {
            check_alignment: true,
            check_whitespace: false, // 默认不检查空白字符数量
            check_table_structure: true,
            whitespace_tolerance: 0,
        }
    }

    /// 设置是否检查列对齐
    pub fn check_alignment(mut self, check: bool) -> Self {
        self.check_alignment = check;
        self
    }

    /// 设置是否检查空白字符
    pub fn check_whitespace(mut self, check: bool) -> Self {
        self.check_whitespace = check;
        self
    }

    /// 设置空白字符容差
    pub fn whitespace_tolerance(mut self, tolerance: usize) -> Self {
        self.whitespace_tolerance = tolerance;
        self
    }

    /// 设置是否检查表格结构
    pub fn check_table_structure(mut self, check: bool) -> Self {
        self.check_table_structure = check;
        self
    }

    /// 验证表格结构
    fn validate_table_structure(&self, native: &str, rust: &str) -> ValidationResult {
        let native_lines: Vec<&str> = native.lines().collect();
        let rust_lines: Vec<&str> = rust.lines().collect();

        // 检查行数
        if native_lines.len() != rust_lines.len() {
            return Err(ValidationError::FormatError {
                message: format!(
                    "Line count mismatch: native={}, rust={}",
                    native_lines.len(),
                    rust_lines.len()
                ),
            });
        }

        // 检查每行的字段数量
        for (i, (native_line, rust_line)) in native_lines.iter().zip(rust_lines.iter()).enumerate()
        {
            let native_fields: Vec<&str> = native_line.split_whitespace().collect();
            let rust_fields: Vec<&str> = rust_line.split_whitespace().collect();

            if native_fields.len() != rust_fields.len() {
                return Err(ValidationError::FormatError {
                    message: format!(
                        "Field count mismatch at line {}: native={}, rust={}",
                        i + 1,
                        native_fields.len(),
                        rust_fields.len()
                    ),
                });
            }
        }

        Ok(())
    }

    /// 验证列对齐
    fn validate_alignment(&self, native: &str, rust: &str) -> ValidationResult {
        let native_lines: Vec<&str> = native.lines().collect();
        let rust_lines: Vec<&str> = rust.lines().collect();

        for (i, (native_line, rust_line)) in native_lines.iter().zip(rust_lines.iter()).enumerate()
        {
            // 检查每个字段的起始位置
            let native_positions = self.get_field_positions(native_line);
            let rust_positions = self.get_field_positions(rust_line);

            if native_positions.len() != rust_positions.len() {
                continue; // 字段数量不同，由 table_structure 检查处理
            }

            // 检查字段位置是否对齐
            for (j, (native_pos, rust_pos)) in native_positions
                .iter()
                .zip(rust_positions.iter())
                .enumerate()
            {
                let pos_diff = (*native_pos as i32 - *rust_pos as i32).unsigned_abs() as usize;
                if pos_diff > self.whitespace_tolerance {
                    return Err(ValidationError::FormatError {
                        message: format!(
                            "Alignment mismatch at line {}, field {}: native_pos={}, rust_pos={}, diff={}",
                            i + 1,
                            j + 1,
                            native_pos,
                            rust_pos,
                            pos_diff
                        ),
                    });
                }
            }
        }

        Ok(())
    }

    /// 获取每个字段的起始位置
    fn get_field_positions(&self, line: &str) -> Vec<usize> {
        let mut positions = Vec::new();
        let mut in_field = false;
        let mut pos = 0;

        for ch in line.chars() {
            if !ch.is_whitespace() {
                if !in_field {
                    positions.push(pos);
                    in_field = true;
                }
            } else {
                in_field = false;
            }
            pos += ch.len_utf8();
        }

        positions
    }

    /// 验证空白字符
    fn validate_whitespace(&self, native: &str, rust: &str) -> ValidationResult {
        if native == rust {
            return Ok(());
        }

        // 逐字符比较
        let native_chars: Vec<char> = native.chars().collect();
        let rust_chars: Vec<char> = rust.chars().collect();

        if native_chars.len() != rust_chars.len() {
            return Err(ValidationError::FormatError {
                message: format!(
                    "Character count mismatch: native={}, rust={}",
                    native_chars.len(),
                    rust_chars.len()
                ),
            });
        }

        for (i, (native_ch, rust_ch)) in native_chars.iter().zip(rust_chars.iter()).enumerate() {
            if native_ch != rust_ch {
                return Err(ValidationError::FormatError {
                    message: format!(
                        "Character mismatch at position {}: native='{}' (U+{:04X}), rust='{}' (U+{:04X})",
                        i,
                        native_ch.escape_default(),
                        *native_ch as u32,
                        rust_ch.escape_default(),
                        *rust_ch as u32
                    ),
                });
            }
        }

        Ok(())
    }
}

impl Default for FormatValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputValidator for FormatValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 如果完全相同，直接返回成功
        if native == rust {
            return Ok(());
        }

        // 检查表格结构
        if self.check_table_structure {
            self.validate_table_structure(native, rust)?;
        }

        // 检查列对齐
        if self.check_alignment {
            self.validate_alignment(native, rust)?;
        }

        // 检查空白字符
        if self.check_whitespace {
            self.validate_whitespace(native, rust)?;
        }

        Ok(())
    }

    fn name(&self) -> &str {
        "FormatValidator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_output() {
        let validator = FormatValidator::new();
        let text = "Col1  Col2  Col3\n1     2     3";
        assert!(validator.validate(text, text).is_ok());
    }

    #[test]
    fn test_table_structure() {
        let validator = FormatValidator::new();
        let native = "Col1  Col2  Col3\n1     2     3";
        let rust = "Col1  Col2  Col3\n1     2     3     4"; // 额外的字段
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_line_count_mismatch() {
        let validator = FormatValidator::new();
        let native = "Line1\nLine2";
        let rust = "Line1\nLine2\nLine3";
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_alignment_with_tolerance() {
        let validator = FormatValidator::new()
            .check_alignment(true)
            .whitespace_tolerance(2);

        let native = "Col1    Col2    Col3";
        let rust = "Col1   Col2   Col3"; // 少一个空格
        assert!(validator.validate(native, rust).is_ok());
    }

    #[test]
    fn test_alignment_strict() {
        let validator = FormatValidator::new()
            .check_alignment(true)
            .whitespace_tolerance(0);

        let native = "Col1    Col2    Col3";
        let rust = "Col1   Col2   Col3"; // 少一个空格
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_whitespace_check() {
        let validator = FormatValidator::new().check_whitespace(true);

        let native = "Hello  World";
        let rust = "Hello World"; // 少一个空格
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_disable_checks() {
        let validator = FormatValidator::new()
            .check_alignment(false)
            .check_table_structure(false)
            .check_whitespace(false);

        let native = "Col1  Col2\n1     2";
        let rust = "Col1 Col2\n1    2    3"; // 完全不同的格式
                                             // 所有检查都禁用，应该通过（因为没有检查）
                                             // 但实际上会失败，因为内容不同
        assert!(validator.validate(native, rust).is_ok());
    }
}
