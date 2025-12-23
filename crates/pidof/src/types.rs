//! pidof 核心类型定义
//!
//! 本模块定义了 pidof 命令使用的所有核心数据类型，包括：
//! - [`MatchResult`] - 进程匹配结果
//!
//! # 示例
//!
//! ```rust
//! use pidof::types::MatchResult;
//!
//! // 创建空结果
//! let empty = MatchResult::empty();
//! assert!(!empty.found);
//! assert!(empty.pids.is_empty());
//!
//! // 创建包含 PID 的结果
//! let result = MatchResult::with_pids(vec![1234, 5678]);
//! assert!(result.found);
//! assert_eq!(result.pids.len(), 2);
//! ```

use std::collections::HashSet;

/// 进程匹配结果
///
/// 表示 pidof 查找操作的结果，包含匹配的 PID 列表和是否找到匹配的标志。
///
/// # 字段
///
/// - `pids`: 匹配的进程 ID 列表
/// - `found`: 是否找到至少一个匹配的进程
///
/// # 示例
///
/// ```rust
/// use pidof::types::MatchResult;
///
/// // 创建空结果（未找到匹配）
/// let empty = MatchResult::empty();
/// assert!(!empty.found);
///
/// // 创建包含 PID 的结果
/// let result = MatchResult::with_pids(vec![1234, 5678]);
/// assert!(result.found);
/// assert_eq!(result.pids, vec![1234, 5678]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchResult {
    /// 匹配的 PID 列表
    pub pids: Vec<i32>,
    /// 是否找到匹配
    pub found: bool,
}

impl MatchResult {
    /// 创建空结果
    ///
    /// 返回一个表示未找到任何匹配进程的结果。
    ///
    /// # 返回值
    ///
    /// 返回 `MatchResult`，其中 `pids` 为空，`found` 为 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::types::MatchResult;
    ///
    /// let result = MatchResult::empty();
    /// assert!(result.pids.is_empty());
    /// assert!(!result.found);
    /// ```
    pub fn empty() -> Self {
        Self {
            pids: Vec::new(),
            found: false,
        }
    }

    /// 创建包含 PID 的结果
    ///
    /// 根据提供的 PID 列表创建匹配结果。如果列表非空，则 `found` 为 `true`。
    ///
    /// # 参数
    ///
    /// - `pids`: 匹配的进程 ID 列表
    ///
    /// # 返回值
    ///
    /// 返回 `MatchResult`，其中 `found` 根据 `pids` 是否为空自动设置。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::types::MatchResult;
    ///
    /// // 非空列表
    /// let result = MatchResult::with_pids(vec![1234, 5678]);
    /// assert!(result.found);
    /// assert_eq!(result.pids.len(), 2);
    ///
    /// // 空列表
    /// let empty = MatchResult::with_pids(vec![]);
    /// assert!(!empty.found);
    /// ```
    pub fn with_pids(pids: Vec<i32>) -> Self {
        let found = !pids.is_empty();
        Self { pids, found }
    }

    /// 检查是否找到匹配
    ///
    /// # 返回值
    ///
    /// 如果找到至少一个匹配的进程，返回 `true`；否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::types::MatchResult;
    ///
    /// let result = MatchResult::with_pids(vec![1234]);
    /// assert!(result.is_found());
    ///
    /// let empty = MatchResult::empty();
    /// assert!(!empty.is_found());
    /// ```
    pub fn is_found(&self) -> bool {
        self.found
    }

    /// 获取 PID 数量
    ///
    /// # 返回值
    ///
    /// 返回匹配的 PID 数量。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::types::MatchResult;
    ///
    /// let result = MatchResult::with_pids(vec![1234, 5678, 9012]);
    /// assert_eq!(result.len(), 3);
    /// ```
    pub fn len(&self) -> usize {
        self.pids.len()
    }

    /// 检查结果是否为空
    ///
    /// # 返回值
    ///
    /// 如果没有匹配的 PID，返回 `true`；否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::types::MatchResult;
    ///
    /// let empty = MatchResult::empty();
    /// assert!(empty.is_empty());
    ///
    /// let result = MatchResult::with_pids(vec![1234]);
    /// assert!(!result.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.pids.is_empty()
    }
}

impl Default for MatchResult {
    fn default() -> Self {
        Self::empty()
    }
}

/// pidof 配置
///
/// 包含 pidof 命令的所有运行时配置选项。
/// 此结构体将在后续重构中移至 config.rs 模块。
#[derive(Debug, Clone)]
pub struct Config {
    /// 要查找的程序名列表
    pub programs: Vec<String>,

    /// 只返回一个 PID
    pub single_shot: bool,

    /// 只返回与 pidof 相同根目录的进程
    pub check_root: bool,

    /// 安静模式
    pub quiet: bool,

    /// 显示工作线程
    pub with_workers: bool,

    /// 匹配脚本
    pub scripts: bool,

    /// 要忽略的 PID 集合
    pub omit_pids: HashSet<i32>,

    /// 包含线程（轻量级进程）
    pub lightweight: bool,

    /// 输出分隔符
    pub separator: String,

    /// 显示帮助
    pub help: bool,

    /// 显示版本
    pub version: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            programs: Vec::new(),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== MatchResult 测试 ====================

    #[test]
    fn test_match_result_empty() {
        let result = MatchResult::empty();
        assert!(result.pids.is_empty());
        assert!(!result.found);
        assert!(!result.is_found());
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_match_result_with_pids() {
        let result = MatchResult::with_pids(vec![1234, 5678]);
        assert_eq!(result.pids, vec![1234, 5678]);
        assert!(result.found);
        assert!(result.is_found());
        assert!(!result.is_empty());
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_match_result_with_empty_pids() {
        let result = MatchResult::with_pids(vec![]);
        assert!(result.pids.is_empty());
        assert!(!result.found);
        assert!(!result.is_found());
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_match_result_with_single_pid() {
        let result = MatchResult::with_pids(vec![42]);
        assert_eq!(result.pids, vec![42]);
        assert!(result.found);
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_match_result_default() {
        let result = MatchResult::default();
        assert!(result.pids.is_empty());
        assert!(!result.found);
    }

    #[test]
    fn test_match_result_clone() {
        let result = MatchResult::with_pids(vec![1234, 5678]);
        let cloned = result.clone();
        assert_eq!(result.pids, cloned.pids);
        assert_eq!(result.found, cloned.found);
    }

    #[test]
    fn test_match_result_equality() {
        let result1 = MatchResult::with_pids(vec![1234, 5678]);
        let result2 = MatchResult::with_pids(vec![1234, 5678]);
        let result3 = MatchResult::with_pids(vec![1234]);

        assert_eq!(result1, result2);
        assert_ne!(result1, result3);
    }

    #[test]
    fn test_match_result_debug() {
        let result = MatchResult::with_pids(vec![1234]);
        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("MatchResult"));
        assert!(debug_str.contains("1234"));
        assert!(debug_str.contains("found"));
    }

    // ==================== Config 测试 ====================

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.programs.is_empty());
        assert!(!config.single_shot);
        assert!(!config.check_root);
        assert!(!config.quiet);
        assert!(!config.with_workers);
        assert!(!config.scripts);
        assert!(config.omit_pids.is_empty());
        assert!(!config.lightweight);
        assert_eq!(config.separator, " ");
        assert!(!config.help);
        assert!(!config.version);
    }

    #[test]
    fn test_config_clone() {
        let mut config = Config::default();
        config.programs.push("test".to_string());
        config.single_shot = true;
        config.omit_pids.insert(123);

        let cloned = config.clone();
        assert_eq!(cloned.programs, config.programs);
        assert_eq!(cloned.single_shot, config.single_shot);
        assert_eq!(cloned.omit_pids, config.omit_pids);
    }

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("programs"));
        assert!(debug_str.contains("single_shot"));
    }
}
