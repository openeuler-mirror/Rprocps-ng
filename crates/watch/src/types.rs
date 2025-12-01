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

/// watch 命令的配置
///
/// 包含所有命令行选项和运行时配置。
#[derive(Debug, Clone)]
pub struct Config {
    /// 要执行的命令及其参数
    pub command: Vec<String>,
    
    /// 执行间隔（秒），默认为 2.0
    /// 对应 -n, --interval 选项
    pub interval: f64,
    
    /// 是否使用精确间隔模式
    /// 对应 -p, --precise 选项
    pub precise: bool,
    
    /// 是否显示标题栏
    /// 对应 -t, --no-title 选项（取反）
    pub show_title: bool,
    
    /// 是否启用自动换行
    /// 对应 -w, --no-wrap 选项（取反）
    pub wrap: bool,
    
    /// 是否使用 exec 直接执行命令（不通过 shell）
    /// 对应 -x, --exec 选项
    pub use_exec: bool,
    
    /// 颜色模式
    /// 对应 -c, --color 和 -C, --no-color 选项
    pub color_mode: ColorMode,
    
    /// 差异高亮模式（None 表示不启用差异检测）
    /// 对应 -d, --differences 选项
    pub diff_mode: Option<DiffMode>,
    
    /// 退出条件
    /// 对应 -e, --errexit, -g, --chgexit, -q, --equexit 选项
    pub exit_condition: ExitCondition,
    
    /// 命令返回非零退出码时是否发出蜂鸣声
    /// 对应 -b, --beep 选项
    pub beep_on_error: bool,
    
    /// 终端大小改变时是否重新运行命令
    /// 对应 -r, --no-rerun 选项（取反）
    pub rerun_on_resize: bool,
}
