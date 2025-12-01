//! 核心类型定义
//!
//! 本模块定义了 watch 命令使用的所有核心数据类型，包括：
//! - 配置类型（Config, ColorMode, DiffMode 等）
//! - 运行时类型（CommandOutput, DisplayState 等）
//! - 错误类型（WatchError）

/// 颜色模式
///
/// 控制 ANSI 颜色序列的解释方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// 自动检测终端是否支持颜色
    Auto,
    /// 总是解释颜色序列
    Always,
    /// 从不解释颜色序列
    Never,
}

/// 差异高亮模式
///
/// 控制输出变化的高亮显示方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMode {
    /// 临时高亮：仅在下一次更新前高亮变化
    Temporary,
    /// 永久高亮：持续高亮所有变化，直到输出再次改变
    Permanent,
}
