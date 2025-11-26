//! 容差验证器
//!
//! 处理动态数据的数值容差验证

use crate::framework::validator::{OutputValidator, ValidationError, ValidationResult};
use regex::Regex;

/// 数值容差验证器
///
/// 用于验证包含动态数值的输出，允许一定范围内的数值差异
#[derive(Debug, Clone)]
pub struct ToleranceValidator {
    /// 绝对容差（数值差异）
    pub absolute_tolerance: f64,
    /// 相对容差（百分比）
    pub relative_tolerance: f64,
    /// 是否忽略空白差异
    pub ignore_whitespace: bool,
}

impl ToleranceValidator {
    /// 创建新的容差验证器
    pub fn new() -> Self {
        Self {
            absolute_tolerance: 1000.0, // 默认允许1000的差异（对于内存KB值）
            relative_tolerance: 0.01,   // 默认允许1%的相对差异
            ignore_whitespace: true,
        }
    }

    /// 设置绝对容差
    pub fn absolute_tolerance(mut self, tolerance: f64) -> Self {
        self.absolute_tolerance = tolerance;
        self
    }

    /// 设置相对容差
    pub fn relative_tolerance(mut self, tolerance: f64) -> Self {
        self.relative_tolerance = tolerance;
        self
    }

    /// 设置是否忽略空白
    pub fn ignore_whitespace(mut self, ignore: bool) -> Self {
        self.ignore_whitespace = ignore;
        self
    }

    /// 提取文本中的所有数值
    fn extract_numbers(&self, text: &str) -> Vec<(usize, f64)> {
        let re = Regex::new(r"\d+\.?\d*").unwrap();
        re.find_iter(text)
            .filter_map(|m| {
                let pos = m.start();
                let num = m.as_str().parse::<f64>().ok()?;
                Some((pos, num))
            })
            .collect()
    }

    /// 检查两个数值是否在容差范围内
    fn numbers_match(&self, a: f64, b: f64) -> bool {
        let abs_diff = (a - b).abs();
        
        // 检查绝对容差
        if abs_diff <= self.absolute_tolerance {
            return true;
        }
        
        // 检查相对容差
        let max_val = a.abs().max(b.abs());
        if max_val > 0.0 {
            let rel_diff = abs_diff / max_val;
            if rel_diff <= self.relative_tolerance {
                return true;
            }
        }
        
        false
    }

    /// 标准化文本（移除空白差异）
    fn normalize_text(&self, text: &str) -> String {
        if self.ignore_whitespace {
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        } else {
            text.to_string()
        }
    }
}

impl Default for ToleranceValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputValidator for ToleranceValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 标准化文本
        let native_norm = self.normalize_text(native);
        let rust_norm = self.normalize_text(rust);

        // 如果完全相同，直接返回成功
        if native_norm == rust_norm {
            return Ok(());
        }

        // 提取数值
        let native_nums = self.extract_numbers(&native_norm);
        let rust_nums = self.extract_numbers(&rust_norm);

        // 检查数值数量是否相同
        if native_nums.len() != rust_nums.len() {
            return Err(ValidationError::FormatError {
                message: format!(
                    "Number count mismatch: native has {}, rust has {}",
                    native_nums.len(),
                    rust_nums.len()
                ),
            });
        }

        // 逐个对比数值
        for ((pos_n, num_n), (_pos_r, num_r)) in native_nums.iter().zip(rust_nums.iter()) {
            if !self.numbers_match(*num_n, *num_r) {
                return Err(ValidationError::OutputMismatch {
                    field: format!("number at position {}", pos_n),
                    expected: num_n.to_string(),
                    actual: num_r.to_string(),
                });
            }
        }

        // 检查非数值部分是否相同
        let native_text = Regex::new(r"\d+\.?\d*")
            .unwrap()
            .replace_all(&native_norm, "N");
        let rust_text = Regex::new(r"\d+\.?\d*")
            .unwrap()
            .replace_all(&rust_norm, "N");

        if native_text != rust_text {
            return Err(ValidationError::FormatError {
                message: format!(
                    "Text structure differs:\nNative: {}\nRust:   {}",
                    native_text, rust_text
                ),
            });
        }

        Ok(())
    }

    fn name(&self) -> &str {
        "ToleranceValidator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_output() {
        let validator = ToleranceValidator::new();
        let text = "Mem: 1000 2000 3000";
        assert!(validator.validate(text, text).is_ok());
    }

    #[test]
    fn test_within_absolute_tolerance() {
        let validator = ToleranceValidator::new().absolute_tolerance(100.0);
        let native = "Mem: 1000 2000 3000";
        let rust = "Mem: 1050 2050 3050";
        assert!(validator.validate(native, rust).is_ok());
    }

    #[test]
    fn test_exceeds_tolerance() {
        let validator = ToleranceValidator::new().absolute_tolerance(10.0);
        let native = "Mem: 1000 2000 3000";
        let rust = "Mem: 1100 2000 3000";
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_whitespace_ignored() {
        let validator = ToleranceValidator::new().ignore_whitespace(true);
        let native = "Mem:  1000   2000  3000";
        let rust = "Mem: 1000 2000 3000";
        assert!(validator.validate(native, rust).is_ok());
    }

    #[test]
    fn test_text_structure_differs() {
        let validator = ToleranceValidator::new();
        let native = "Mem: 1000 2000";
        let rust = "Memory: 1000 2000";
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_relative_tolerance() {
        let validator = ToleranceValidator::new()
            .absolute_tolerance(0.0)
            .relative_tolerance(0.01); // 1%
        let native = "Value: 10000";
        let rust = "Value: 10050"; // 0.5% difference
        assert!(validator.validate(native, rust).is_ok());
    }
}