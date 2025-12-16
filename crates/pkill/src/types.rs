//! pkill 类型定义
//!
//! 复用 pgrep 的匹配类型，定义信号相关类型。

// 复用 pgrep 的类型
pub use pgrep::types::{MatchMode, MatchResult, ProcessFilter, SelectMode};

// 信号类型将在任务 2 中实现
