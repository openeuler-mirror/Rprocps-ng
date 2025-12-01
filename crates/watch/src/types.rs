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
