//! 核心类型定义
//!
//! 定义 pgrep 使用的核心数据类型。

/// 匹配模式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum MatchMode {
    /// 匹配进程名
    #[default]
    ProcessName,
    /// 匹配完整命令行
    FullCommand,
}

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum OutputFormat {
    /// 仅 PID
    #[default]
    PidOnly,
    /// PID 和进程名
    PidAndName,
    /// PID 和完整命令行
    PidAndCommand,
    /// 计数
    Count,
}

/// 选择模式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SelectMode {
    /// 所有匹配
    #[default]
    All,
    /// 最新进程
    Newest,
    /// 最旧进程
    Oldest,
}

/// 进程过滤条件
#[derive(Clone, Debug, Default)]
pub struct ProcessFilter {
    /// 有效用户
    pub euids: Vec<u32>,
    /// 真实用户
    pub uids: Vec<u32>,
    /// 进程组
    pub pgroups: Vec<i32>,
    /// 终端
    pub ttys: Vec<String>,
    /// 父进程
    pub ppids: Vec<i32>,
    /// 会话
    pub sids: Vec<i32>,
}

/// 匹配结果
#[derive(Clone, Debug)]
pub struct MatchResult {
    /// 进程 ID
    pub pid: i32,
    /// 进程名
    pub name: String,
    /// 完整命令行
    pub cmdline: String,
    /// 启动时间
    pub start_time: u64,
}
