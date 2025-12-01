//! 输出差异检测
//!
//! 本模块负责检测命令输出的变化，包括：
//! - 快速变化检测
//! - 行级差异分析
//! - 字符级差异定位
//! - 支持临时和永久高亮模式

use crate::types::DiffMode;

/// 输出差异检测器
///
/// 负责比较两个命令输出，检测变化并生成高亮信息。
///
/// # 功能特性
///
/// - **快速检测**：快速判断输出是否有变化
/// - **行级比较**：逐行比较输出内容
/// - **字符级定位**：精确定位变化的字符位置
/// - **双模式支持**：临时高亮和永久高亮
///
/// # 使用示例
///
/// ```
/// use watch::differ::OutputDiffer;
/// use watch::types::DiffMode;
///
/// let differ = OutputDiffer::new(DiffMode::Temporary);
///
/// let old_output = "line1\nline2\n";
/// let new_output = "line1\nline3\n";
///
/// // 快速检查是否有变化
/// if differ.has_changes(old_output, new_output) {
///     // 获取详细的变化信息
///     let changes = differ.diff(old_output, new_output);
///     println!("Found {} changes", changes.len());
/// }
/// ```
pub struct OutputDiffer {
    /// 差异高亮模式
    mode: DiffMode,
}

impl OutputDiffer {
    /// 创建新的差异检测器
    ///
    /// # 参数
    ///
    /// - `mode`: 差异高亮模式（临时或永久）
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::DiffMode;
    ///
    /// // 创建临时高亮模式的检测器
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    ///
    /// // 创建永久高亮模式的检测器
    /// let differ_permanent = OutputDiffer::new(DiffMode::Permanent);
    /// ```
    pub fn new(mode: DiffMode) -> Self {
        Self { mode }
    }

    /// 获取当前的差异模式
    ///
    /// # 返回值
    ///
    /// 返回当前使用的 [`DiffMode`]
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::DiffMode;
    ///
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    /// assert_eq!(differ.mode(), DiffMode::Temporary);
    /// ```
    pub fn mode(&self) -> DiffMode {
        self.mode
    }

    /// 快速检查两个输出是否有变化
    ///
    /// 这是一个高效的方法，用于快速判断输出是否发生了变化，
    /// 而不需要计算详细的差异信息。
    ///
    /// # 参数
    ///
    /// - `old`: 旧的输出内容
    /// - `new`: 新的输出内容
    ///
    /// # 返回值
    ///
    /// - `true`: 输出有变化
    /// - `false`: 输出无变化
    ///
    /// # 性能
    ///
    /// 时间复杂度：O(min(n, m))，其中 n 和 m 是两个字符串的长度。
    /// 在大多数情况下，该方法会在发现第一个不同字符时立即返回。
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::DiffMode;
    ///
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    ///
    /// // 相同的输出
    /// assert!(!differ.has_changes("hello\n", "hello\n"));
    ///
    /// // 不同的输出
    /// assert!(differ.has_changes("hello\n", "world\n"));
    ///
    /// // 长度不同
    /// assert!(differ.has_changes("hello\n", "hello\nworld\n"));
    /// ```
    pub fn has_changes(&self, old: &str, new: &str) -> bool {
        // 快速路径：如果长度不同，肯定有变化
        if old.len() != new.len() {
            return true;
        }

        // 逐字节比较，发现第一个不同就返回
        old.as_bytes() != new.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_with_temporary_mode() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        assert_eq!(differ.mode(), DiffMode::Temporary);
    }

    #[test]
    fn test_new_with_permanent_mode() {
        let differ = OutputDiffer::new(DiffMode::Permanent);
        assert_eq!(differ.mode(), DiffMode::Permanent);
    }

    #[test]
    fn test_mode_getter() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let mode = differ.mode();
        assert_eq!(mode, DiffMode::Temporary);
    }

    // has_changes() 测试
    #[test]
    fn test_has_changes_identical() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        assert!(!differ.has_changes("hello\n", "hello\n"));
        assert!(!differ.has_changes("", ""));
        assert!(!differ.has_changes("line1\nline2\n", "line1\nline2\n"));
    }

    #[test]
    fn test_has_changes_different_content() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        assert!(differ.has_changes("hello\n", "world\n"));
        assert!(differ.has_changes("line1\n", "line2\n"));
        assert!(differ.has_changes("a", "b"));
    }

    #[test]
    fn test_has_changes_different_length() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        assert!(differ.has_changes("hello\n", "hello\nworld\n"));
        assert!(differ.has_changes("short", "longer string"));
        assert!(differ.has_changes("", "something"));
        assert!(differ.has_changes("something", ""));
    }

    #[test]
    fn test_has_changes_whitespace_sensitive() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        // 空格差异应该被检测到
        assert!(differ.has_changes("hello", "hello "));
        assert!(differ.has_changes("hello\n", "hello\n\n"));
        assert!(differ.has_changes("line1\nline2", "line1\n line2"));
    }

    #[test]
    fn test_has_changes_unicode() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        // Unicode 字符串
        assert!(!differ.has_changes("你好\n", "你好\n"));
        assert!(differ.has_changes("你好\n", "世界\n"));
        assert!(differ.has_changes("emoji: 😀", "emoji: 😁"));
    }

    #[test]
    fn test_has_changes_mode_independence() {
        // has_changes 的结果不应该依赖于 mode
        let differ_temp = OutputDiffer::new(DiffMode::Temporary);
        let differ_perm = OutputDiffer::new(DiffMode::Permanent);

        let old = "hello\n";
        let new = "world\n";

        assert_eq!(
            differ_temp.has_changes(old, new),
            differ_perm.has_changes(old, new)
        );
    }
}
