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

/// 退出条件
///
/// 定义 watch 命令何时应该退出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitCondition {
    /// 用户中断（Ctrl+C）
    UserInterrupt,
    /// 命令返回非零退出码时退出（-e, --errexit）
    OnError,
    /// 输出发生变化时退出（-g, --chgexit）
    OnChange,
    /// 输出在指定次数内未发生变化时退出（-q, --equexit）
    /// 参数为连续未变化的次数
    OnNoChange(usize),
}
