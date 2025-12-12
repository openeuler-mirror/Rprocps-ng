//! 核心类型定义
//!
//! 定义 skill 命令使用的核心数据类型。

/// 选择条件
#[derive(Clone, Debug, Default)]
pub struct SelectCriteria {
    /// 按用户选择
    pub users: Vec<String>,
    /// 按终端选择
    pub ttys: Vec<String>,
    /// 按命令选择
    pub commands: Vec<String>,
    /// 按 PID 选择
    pub pids: Vec<i32>,
}

/// 信号定义
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signal {
    /// 信号编号
    pub number: i32,
    /// 信号名称
    pub name: &'static str,
}

/// 匹配的进程
#[derive(Clone, Debug)]
pub struct MatchedProcess {
    /// 进程 ID
    pub pid: i32,
    /// 用户名
    pub user: String,
    /// 终端
    pub tty: Option<String>,
    /// 命令
    pub command: String,
}
