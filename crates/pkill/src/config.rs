//! 运行时配置
//!
//! 定义 pkill 的运行时配置。
//! 将在任务 6 中完善实现。

use crate::types::{MatchMode, ProcessFilter, SelectMode};

/// 运行时配置
///
/// 包含 pkill 运行所需的所有配置选项。
#[derive(Debug, Clone)]
pub struct Config {
    /// 匹配模式（正则表达式）
    pub pattern: String,
    /// 匹配模式：进程名或完整命令行
    pub match_mode: MatchMode,
    /// 是否精确匹配
    pub exact: bool,
    /// 是否大小写不敏感
    pub ignore_case: bool,
    /// 选择模式：全部、最新或最旧
    pub select_mode: SelectMode,
    /// 过滤条件
    pub filter: ProcessFilter,
    /// 要发送的信号编号
    pub signal: i32,
    /// 是否回显匹配的进程
    pub echo: bool,
    /// 是否仅计数
    pub count: bool,
    /// sigqueue 传递的值
    pub queue_value: Option<i32>,
    /// 是否要求信号处理器存在
    pub require_handler: bool,
    /// 启动时间过滤（秒）
    pub older_than: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            match_mode: MatchMode::default(),
            exact: false,
            ignore_case: false,
            select_mode: SelectMode::default(),
            filter: ProcessFilter::default(),
            signal: 15, // SIGTERM
            echo: false,
            count: false,
            queue_value: None,
            require_handler: false,
            older_than: None,
        }
    }
}
