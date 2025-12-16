//! 信号发送功能
//!
//! 定义信号发送器，用于向进程发送信号。
//! 将在任务 4 中完善实现。

use crate::error::PkillError;

/// 信号发送结果
#[derive(Debug)]
pub struct SendResult {
    /// 进程 ID
    pub pid: i32,
    /// 发送结果
    pub result: Result<(), PkillError>,
}

/// 信号发送器
///
/// 封装 libc::kill() 系统调用。
#[derive(Debug, Clone, Copy, Default)]
pub struct SignalSender;

impl SignalSender {
    /// 创建新的信号发送器
    pub fn new() -> Self {
        Self
    }
}
