//! pwdx 类型定义（临时占位符）
//!
//! 此文件将在后续任务中重写

/// pwdx 配置
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct Config {
    /// 要查询的 PID 列表
    pub pids: Vec<i32>,

    /// 显示帮助
    pub help: bool,

    /// 显示版本
    pub version: bool,
}
