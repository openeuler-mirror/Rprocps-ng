//! pwdx 配置模块（临时占位符）
//!
//! 此文件将在任务 5 中完善

/// 运行时配置
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct Config {
    /// 要查询的 PID 列表
    pub pids: Vec<i32>,

    /// 显示帮助（临时字段，将在任务 4-5 中移除）
    pub help: bool,

    /// 显示版本（临时字段，将在任务 4-5 中移除）
    pub version: bool,
}
