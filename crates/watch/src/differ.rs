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
}
