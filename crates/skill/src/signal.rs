//! 信号发送功能
//!
//! 定义信号发送器，用于向进程发送信号。

/// 信号发送器
pub struct SignalSender;

impl SignalSender {
    /// 创建新的信号发送器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SignalSender {
    fn default() -> Self {
        Self::new()
    }
}
