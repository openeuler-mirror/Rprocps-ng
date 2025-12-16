//! 核心类型定义
//!
//! 定义 snice 命令使用的核心数据类型。
//! 复用 skill 的选择条件和匹配进程类型。

// 复用 skill 的类型定义
pub use skill::types::{MatchedProcess, SelectCriteria};

/// Nice 值最小值（最高优先级）
pub const NICE_MIN: i32 = -20;

/// Nice 值最大值（最低优先级）
pub const NICE_MAX: i32 = 19;

/// Nice 值默认值
pub const NICE_DEFAULT: i32 = 4;
