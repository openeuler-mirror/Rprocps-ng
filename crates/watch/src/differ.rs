//! 输出差异检测模块
//!
//! 本模块提供了高效的文本差异检测功能，用于比较命令的两次输出结果，
//! 并精确定位发生变化的位置。这是 watch 命令实现高亮显示变化的核心模块。
//!
//! # 功能特性
//!
//! - **快速变化检测**：O(min(n, m)) 时间复杂度快速判断是否有变化
//! - **行级差异分析**：O(n + m) 时间复杂度检测新增、删除和修改的行
//! - **字符级差异定位**：O(min(n, m)) 时间复杂度精确定位变化的字符位置
//! - **双模式支持**：支持临时高亮（仅高亮最新变化）和永久高亮（累积所有变化）
//! - **Unicode 友好**：正确处理多字节字符（中文、Emoji 等）
//! - **性能优化**：早期退出、容量预分配、迭代器优化等多种性能优化技术
//!
//! # 架构设计
//!
//! 差异检测采用三层架构：
//!
//! 1. **快速检查层** ([`has_changes`](OutputDiffer::has_changes))
//!    - 快速判断是否有变化，无需计算详细差异
//!    - 先比较长度，再逐字节比较
//!    - 适用于需要快速判断的场景
//!
//! 2. **行级检测层** ([`diff_lines`](OutputDiffer::diff_lines))
//!    - 逐行比较，检测新增、删除和修改的行
//!    - 对修改的行标记整行为变化区域
//!    - 适用于粗粒度的差异显示
//!
//! 3. **字符级检测层** ([`diff_line`](OutputDiffer::diff_line))
//!    - 逐字符比较，精确定位变化位置
//!    - 自动合并连续的变化区域
//!    - 适用于细粒度的差异显示
//!
//! # 算法复杂度
//!
//! | 方法 | 时间复杂度 | 空间复杂度 | 说明 |
//! |------|-----------|-----------|------|
//! | [`has_changes`](OutputDiffer::has_changes) | O(min(n, m)) | O(1) | 早期退出优化 |
//! | [`diff_lines`](OutputDiffer::diff_lines) | O(n + m) | O(k) | k 为变化行数 |
//! | [`diff_line`](OutputDiffer::diff_line) | O(min(n, m)) | O(k) | k 为变化区域数 |
//!
//! 其中 n 和 m 分别表示旧输出和新输出的长度（行数或字符数）。
//!
//! # 使用示例
//!
//! ## 基础用法
//!
//! ```rust
//! use watch::differ::OutputDiffer;
//! use watch::types::DiffMode;
//!
//! // 创建差异检测器
//! let differ = OutputDiffer::new(DiffMode::Temporary);
//!
//! let old_output = "line1\nline2\nline3\n";
//! let new_output = "line1\nmodified\nline3\n";
//!
//! // 快速检查是否有变化
//! if differ.has_changes(old_output, new_output) {
//!     println!("Output has changed!");
//!
//!     // 获取详细的变化信息
//!     let changes = differ.diff(old_output, new_output);
//!     for change in changes {
//!         println!("Line {} changed: {:?}", change.line, change.change_type);
//!     }
//! }
//! ```
//!
//! ## 字符级差异检测
//!
//! ```rust
//! use watch::differ::OutputDiffer;
//! use watch::types::DiffMode;
//!
//! let differ = OutputDiffer::new(DiffMode::Permanent);
//!
//! let old_line = "hello world";
//! let new_line = "hello rust!";
//!
//! // 检测单行的字符级差异
//! let changes = differ.diff_line(0, old_line, new_line);
//! for change in changes {
//!     println!("Changed at columns {}-{}", change.columns.0, change.columns.1);
//! }
//! ```
//!
//! ## 处理 Unicode 文本
//!
//! ```rust
//! use watch::differ::OutputDiffer;
//! use watch::types::DiffMode;
//!
//! let differ = OutputDiffer::new(DiffMode::Temporary);
//!
//! let old = "你好世界\n";
//! let new = "你好地球\n";
//!
//! // 正确处理多字节字符
//! let changes = differ.diff(old, new);
//! assert_eq!(changes.len(), 1);
//! ```
//!
//! ## 性能优化建议
//!
//! 1. **使用快速检查**：在需要频繁检查但不需要详细差异时，使用 [`has_changes`](OutputDiffer::has_changes)
//! 2. **避免重复计算**：缓存差异检测结果，避免对相同内容重复计算
//! 3. **选择合适的模式**：根据需求选择临时或永久高亮模式
//!
//! # 设计考虑
//!
//! ## 为什么使用简单的逐行比较？
//!
//! 虽然存在更复杂的差异算法（如 Myers diff），但对于 watch 命令的使用场景，
//! 简单的逐行比较已经足够：
//!
//! - **实时性要求**：watch 需要快速响应，复杂算法会增加延迟
//! - **输出特点**：命令输出通常是结构化的，行的顺序很少改变
//! - **用户期望**：用户期望看到"当前行"的变化，而不是最优的编辑距离
//!
//! ## 为什么区分行级和字符级？
//!
//! - **灵活性**：允许上层根据需要选择粗粒度或细粒度的差异显示
//! - **性能**：行级检测更快，适合大量输出的场景
//! - **可扩展性**：未来可以添加更多的差异检测策略
//!
//! # 相关模块
//!
//! - [`types`](crate::types): 定义了 [`DiffMode`]、[`Change`] 和 [`ChangeType`] 等核心类型
//! - [`display`](crate::display): 使用差异信息进行高亮显示

use crate::types::{Change, ChangeType, DiffMode};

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

    /// 比较两个输出并返回所有变化
    ///
    /// 执行完整的差异检测，返回所有变化的详细信息。
    ///
    /// # 参数
    ///
    /// - `old`: 旧的输出内容
    /// - `new`: 新的输出内容
    ///
    /// # 返回值
    ///
    /// 返回 [`Change`] 向量，包含所有检测到的变化。
    ///
    /// # 性能
    ///
    /// 时间复杂度：O(n + m)，其中 n 和 m 是两个字符串的行数。
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::DiffMode;
    ///
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    ///
    /// let old = "line1\nline2\nline3\n";
    /// let new = "line1\nmodified\nline3\n";
    ///
    /// let changes = differ.diff(old, new);
    /// assert_eq!(changes.len(), 1);
    /// assert_eq!(changes[0].line, 1); // 第二行（从0开始）
    /// ```
    pub fn diff(&self, old: &str, new: &str) -> Vec<Change> {
        self.diff_lines(old, new)
    }

    /// 执行行级差异检测
    ///
    /// 逐行比较两个输出，检测新增、删除和修改的行。
    ///
    /// # 参数
    ///
    /// - `old`: 旧的输出内容
    /// - `new`: 新的输出内容
    ///
    /// # 返回值
    ///
    /// 返回 [`Change`] 向量，每个元素表示一行的变化。
    ///
    /// # 算法
    ///
    /// 使用简单的逐行比较算法：
    /// 1. 将两个输出分割成行
    /// 2. 逐行比较，记录不同的行
    /// 3. 对于修改的行，标记整行为变化区域
    ///
    /// # 性能
    ///
    /// 时间复杂度：O(n + m)，其中 n 和 m 是两个字符串的行数。
    /// 空间复杂度：O(k)，其中 k 是变化的行数。
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::{DiffMode, ChangeType};
    ///
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    ///
    /// let old = "line1\nline2\n";
    /// let new = "line1\nline3\n";
    ///
    /// let changes = differ.diff_lines(old, new);
    /// assert_eq!(changes.len(), 1);
    /// assert_eq!(changes[0].line, 1);
    /// assert_eq!(changes[0].change_type, ChangeType::Modified);
    /// ```
    pub fn diff_lines(&self, old: &str, new: &str) -> Vec<Change> {
        // 早期退出：如果内容完全相同，直接返回空向量
        if old == new {
            return Vec::new();
        }

        let old_lines: Vec<&str> = old.lines().collect();
        let new_lines: Vec<&str> = new.lines().collect();

        let max_lines = old_lines.len().max(new_lines.len());
        
        // 预分配容量，减少重新分配
        // 估计最多有 max_lines 个变化
        let mut changes = Vec::with_capacity(max_lines.min(16));

        for line_num in 0..max_lines {
            let old_line = old_lines.get(line_num);
            let new_line = new_lines.get(line_num);

            match (old_line, new_line) {
                (Some(old), Some(new)) if old != new => {
                    // 行被修改
                    let line_len = new.len();
                    changes.push(Change {
                        line: line_num,
                        columns: (0, line_len),
                        change_type: ChangeType::Modified,
                    });
                }
                (None, Some(new)) => {
                    // 新增的行
                    let line_len = new.len();
                    changes.push(Change {
                        line: line_num,
                        columns: (0, line_len),
                        change_type: ChangeType::Added,
                    });
                }
                (Some(old), None) => {
                    // 删除的行
                    let line_len = old.len();
                    changes.push(Change {
                        line: line_num,
                        columns: (0, line_len),
                        change_type: ChangeType::Removed,
                    });
                }
                _ => {
                    // 行相同，无变化
                }
            }
        }

        changes
    }

    /// 执行字符级差异检测
    ///
    /// 对单行文本进行字符级比较，精确定位变化的字符位置。
    /// 连续的变化区域会被合并成一个 Change 对象。
    ///
    /// # 参数
    ///
    /// - `line_num`: 行号（从 0 开始）
    /// - `old`: 旧的行内容
    /// - `new`: 新的行内容
    ///
    /// # 返回值
    ///
    /// 返回 [`Change`] 向量，每个元素表示一个连续的变化区域。
    ///
    /// # 算法
    ///
    /// 1. 逐字符比较两个字符串
    /// 2. 记录所有不同的字符位置
    /// 3. 合并连续的变化位置为一个区域
    ///
    /// # 性能
    ///
    /// 时间复杂度：O(min(n, m))，其中 n 和 m 是两个字符串的长度。
    /// 空间复杂度：O(k)，其中 k 是变化区域的数量。
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::differ::OutputDiffer;
    /// use watch::types::{DiffMode, ChangeType};
    ///
    /// let differ = OutputDiffer::new(DiffMode::Temporary);
    ///
    /// let old = "hello world";
    /// let new = "hello rust!";
    ///
    /// let changes = differ.diff_line(0, old, new);
    /// // 检测到 "world" -> "rust!" 的变化
    /// assert!(!changes.is_empty());
    /// ```
    pub fn diff_line(&self, line_num: usize, old: &str, new: &str) -> Vec<Change> {
        // 早期退出：如果内容完全相同，直接返回空向量
        if old == new {
            return Vec::new();
        }

        // 使用迭代器而不是收集到 Vec，减少内存分配
        let mut old_chars = old.chars();
        let mut new_chars = new.chars();

        let mut changes = Vec::new();
        let mut change_start: Option<usize> = None;
        let mut pos = 0;

        loop {
            let old_char = old_chars.next();
            let new_char = new_chars.next();

            // 如果两个都结束了，退出循环
            if old_char.is_none() && new_char.is_none() {
                break;
            }

            let is_different = old_char != new_char;

            if is_different {
                // 发现变化
                if change_start.is_none() {
                    // 开始一个新的变化区域
                    change_start = Some(pos);
                }
            } else {
                // 字符相同
                if let Some(start) = change_start {
                    // 结束当前的变化区域
                    changes.push(Change {
                        line: line_num,
                        columns: (start, pos),
                        change_type: ChangeType::Modified,
                    });
                    change_start = None;
                }
            }

            pos += 1;
        }

        // 处理行尾的变化区域
        if let Some(start) = change_start {
            changes.push(Change {
                line: line_num,
                columns: (start, pos),
                change_type: ChangeType::Modified,
            });
        }

        changes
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

    // diff() 和 diff_lines() 测试
    #[test]
    fn test_diff_no_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\n";
        let new = "line1\nline2\nline3\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_diff_modified_line() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\n";
        let new = "line1\nmodified\nline3\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
        assert_eq!(changes[0].columns, (0, "modified".len()));
    }

    #[test]
    fn test_diff_added_line() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\n";
        let new = "line1\nline2\nline3\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 2);
        assert_eq!(changes[0].change_type, ChangeType::Added);
        assert_eq!(changes[0].columns, (0, "line3".len()));
    }

    #[test]
    fn test_diff_removed_line() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\n";
        let new = "line1\nline2\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 2);
        assert_eq!(changes[0].change_type, ChangeType::Removed);
        assert_eq!(changes[0].columns, (0, "line3".len()));
    }

    #[test]
    fn test_diff_multiple_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\n";
        let new = "modified1\nline2\nmodified3\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 2);
        
        assert_eq!(changes[0].line, 0);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
        
        assert_eq!(changes[1].line, 2);
        assert_eq!(changes[1].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_empty_strings() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        
        // 两个都为空
        let changes = differ.diff("", "");
        assert_eq!(changes.len(), 0);
        
        // 旧的为空，新的有内容
        let changes = differ.diff("", "new line\n");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Added);
        
        // 旧的有内容，新的为空
        let changes = differ.diff("old line\n", "");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Removed);
    }

    #[test]
    fn test_diff_lines_without_trailing_newline() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2";
        let new = "line1\nmodified";

        let changes = differ.diff_lines(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_unicode_content() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "你好\n世界\n";
        let new = "你好\n地球\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    // diff_line() 字符级差异检测测试
    #[test]
    fn test_diff_line_no_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello world", "hello world");
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_diff_line_single_char_change() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello", "hallo");
        
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 0);
        assert_eq!(changes[0].columns, (1, 2)); // 'e' -> 'a'
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_line_multiple_separate_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello world", "hallo warld");
        
        // 应该有两个独立的变化区域
        assert_eq!(changes.len(), 2);
        
        // 第一个变化: 'e' -> 'a'
        assert_eq!(changes[0].columns, (1, 2));
        
        // 第二个变化: 'o' -> 'a'
        assert_eq!(changes[1].columns, (7, 8));
    }

    #[test]
    fn test_diff_line_continuous_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello", "hXYZo");
        
        // 连续的变化应该合并为一个区域
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (1, 4)); // "ell" -> "XYZ"
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_line_different_lengths() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        
        // 新字符串更长
        let changes = differ.diff_line(0, "hello", "hello world");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (5, 11)); // 新增 " world"
        
        // 新字符串更短
        let changes = differ.diff_line(0, "hello world", "hello");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (5, 11)); // 删除 " world"
    }

    #[test]
    fn test_diff_line_end_change() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello", "hellX");
        
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (4, 5)); // 'o' -> 'X'
    }

    #[test]
    fn test_diff_line_start_change() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello", "Xello");
        
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (0, 1)); // 'h' -> 'X'
    }

    #[test]
    fn test_diff_line_unicode_chars() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "你好世界", "你好地球");
        
        // "世界" -> "地球"
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 0);
        assert_eq!(changes[0].columns, (2, 4)); // 字符索引，不是字节索引
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_line_empty_strings() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        
        // 两个都为空
        let changes = differ.diff_line(0, "", "");
        assert_eq!(changes.len(), 0);
        
        // 旧的为空
        let changes = differ.diff_line(0, "", "new");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (0, 3));
        
        // 新的为空
        let changes = differ.diff_line(0, "old", "");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (0, 3));
    }

    // 综合测试和边界情况
    #[test]
    fn test_diff_all_change_types_together() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\nline4\n";
        let new = "line1\nmodified2\nline3\nline5\n";

        let changes = differ.diff(old, new);
        
        // 应该检测到两个修改
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].line, 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
        assert_eq!(changes[1].line, 3);
        assert_eq!(changes[1].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_consecutive_added_lines() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\n";
        let new = "line1\nline2\nline3\nline4\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 3);
        
        for (i, change) in changes.iter().enumerate() {
            assert_eq!(change.line, i + 1);
            assert_eq!(change.change_type, ChangeType::Added);
        }
    }

    #[test]
    fn test_diff_consecutive_removed_lines() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\nline4\n";
        let new = "line1\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 3);
        
        for (i, change) in changes.iter().enumerate() {
            assert_eq!(change.line, i + 1);
            assert_eq!(change.change_type, ChangeType::Removed);
        }
    }

    #[test]
    fn test_diff_very_long_lines() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let long_line = "a".repeat(1000);
        let modified_long_line = format!("{}b", "a".repeat(999));

        let changes = differ.diff(&long_line, &modified_long_line);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_many_lines() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old_lines: Vec<String> = (0..100).map(|i| format!("line{}", i)).collect();
        let mut new_lines = old_lines.clone();
        new_lines[50] = "modified50".to_string();

        let old = old_lines.join("\n");
        let new = new_lines.join("\n");

        let changes = differ.diff(&old, &new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 50);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_special_characters() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "tab\there\nnewline\n";
        let new = "tab\tthere\nnewline\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].line, 0);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_line_with_tabs() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "hello\tworld", "hello\tRust");
        
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
        // "world" -> "Rust"
        assert!(changes[0].columns.0 >= 6);
    }

    #[test]
    fn test_diff_only_whitespace_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "hello world\n";
        let new = "hello  world\n"; // 双空格

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_case_sensitivity() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "Hello World\n";
        let new = "hello world\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_mixed_operations() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line1\nline2\nline3\n";
        let new = "line0\nline1\nmodified3\nline4\n";

        let changes = differ.diff(old, new);
        // line1 -> line0 (modified)
        // line2 -> line1 (modified)
        // line3 -> modified3 (modified)
        // 新增 line4 (added)
        assert_eq!(changes.len(), 4);
    }

    #[test]
    fn test_diff_emoji_changes() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "Hello 😀\n";
        let new = "Hello 😁\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_diff_line_all_different() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let changes = differ.diff_line(0, "abcde", "12345");
        
        // 整行都不同，应该是一个连续的变化区域
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].columns, (0, 5));
        assert_eq!(changes[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn test_has_changes_and_diff_consistency() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let test_cases = vec![
            ("hello\n", "hello\n", false),
            ("hello\n", "world\n", true),
            ("line1\nline2\n", "line1\nline3\n", true),
            ("", "", false),
            ("a", "b", true),
        ];

        for (old, new, expected_has_changes) in test_cases {
            let has_changes = differ.has_changes(old, new);
            let changes = differ.diff(old, new);
            let has_diff = !changes.is_empty();

            assert_eq!(has_changes, expected_has_changes);
            assert_eq!(has_changes, has_diff,
                "has_changes and diff should be consistent for old='{}', new='{}'", old, new);
        }
    }

    #[test]
    fn test_diff_preserves_line_numbers() {
        let differ = OutputDiffer::new(DiffMode::Temporary);
        let old = "line0\nline1\nline2\nline3\nline4\n";
        let new = "line0\nmodified1\nline2\nmodified3\nline4\n";

        let changes = differ.diff(old, new);
        assert_eq!(changes.len(), 2);
        
        // 验证行号正确
        assert_eq!(changes[0].line, 1);
        assert_eq!(changes[1].line, 3);
    }
}
