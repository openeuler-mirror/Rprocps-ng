//! 输出对比器
//! 
//! 提供多种对比策略来验证输出一致性

use std::fmt;

/// 对比结果
#[derive(Debug, Clone)]
pub enum ComparisonResult {
    /// 完全一致
    Identical,
    /// 可接受的差异（如时间戳、PID等动态数据）
    AcceptableDiff {
        reason: String,
    },
    /// 不同
    Different {
        differences: Vec<String>,
    },
    /// 错误
    Error(String),
}

impl ComparisonResult {
    pub fn is_pass(&self) -> bool {
        matches!(self, ComparisonResult::Identical | ComparisonResult::AcceptableDiff { .. })
    }

    pub fn is_fail(&self) -> bool {
        !self.is_pass()
    }
}

impl fmt::Display for ComparisonResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComparisonResult::Identical => write!(f, "✓ Identical"),
            ComparisonResult::AcceptableDiff { reason } => {
                write!(f, "✓ Acceptable difference: {}", reason)
            }
            ComparisonResult::Different { differences } => {
                write!(f, "✗ Different:\n")?;
                for diff in differences {
                    write!(f, "  - {}\n", diff)?;
                }
                Ok(())
            }
            ComparisonResult::Error(e) => write!(f, "✗ Error: {}", e),
        }
    }
}

/// 字节级对比器
pub struct ByteLevelComparator {
    pub ignore_timestamps: bool,
    pub ignore_pids: bool,
    pub ignore_dynamic_values: bool,
}

impl Default for ByteLevelComparator {
    fn default() -> Self {
        Self {
            ignore_timestamps: false,
            ignore_pids: false,
            ignore_dynamic_values: false,
        }
    }
}

impl ByteLevelComparator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn compare(&self, left: &str, right: &str) -> ComparisonResult {
        if left == right {
            return ComparisonResult::Identical;
        }

        // 逐行对比
        let left_lines: Vec<&str> = left.lines().collect();
        let right_lines: Vec<&str> = right.lines().collect();

        if left_lines.len() != right_lines.len() {
            return ComparisonResult::Different {
                differences: vec![format!(
                    "Line count differs: left={}, right={}",
                    left_lines.len(),
                    right_lines.len()
                )],
            };
        }

        let mut differences = Vec::new();
        for (i, (left_line, right_line)) in left_lines.iter().zip(right_lines.iter()).enumerate() {
            if left_line != right_line {
                differences.push(format!(
                    "Line {} differs:\n  Native: {}\n  Rust:   {}",
                    i + 1,
                    left_line,
                    right_line
                ));
            }
        }

        if differences.is_empty() {
            ComparisonResult::Identical
        } else {
            ComparisonResult::Different { differences }
        }
    }

    pub fn compare_bytes(&self, left: &[u8], right: &[u8]) -> ComparisonResult {
        if left == right {
            return ComparisonResult::Identical;
        }

        let mut differences = Vec::new();
        let min_len = left.len().min(right.len());

        for i in 0..min_len {
            if left[i] != right[i] {
                differences.push(format!(
                    "Byte {} differs: left=0x{:02x}, right=0x{:02x}",
                    i, left[i], right[i]
                ));
                if differences.len() >= 10 {
                    differences.push("... (more differences)".to_string());
                    break;
                }
            }
        }

        if left.len() != right.len() {
            differences.push(format!(
                "Length differs: left={}, right={}",
                left.len(),
                right.len()
            ));
        }

        ComparisonResult::Different { differences }
    }
}

/// 结构化对比器
pub struct StructuredComparator {
    // 未来可以添加解析器
}

impl Default for StructuredComparator {
    fn default() -> Self {
        Self {}
    }
}

impl StructuredComparator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn compare(&self, _cmd: &str, left: &str, right: &str) -> ComparisonResult {
        // 目前使用简单的字节级对比
        // 未来可以根据命令类型使用不同的解析器
        ByteLevelComparator::new().compare(left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_comparison() {
        let comparator = ByteLevelComparator::new();
        let result = comparator.compare("hello\nworld", "hello\nworld");
        assert!(result.is_pass());
    }

    #[test]
    fn test_different_comparison() {
        let comparator = ByteLevelComparator::new();
        let result = comparator.compare("hello\nworld", "hello\nrust");
        assert!(result.is_fail());
    }

    #[test]
    fn test_line_count_difference() {
        let comparator = ByteLevelComparator::new();
        let result = comparator.compare("hello\nworld", "hello\nworld\nextra");
        assert!(result.is_fail());
    }
}