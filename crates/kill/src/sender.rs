//! 信号发送模块
//!
//! 本模块提供了向进程发送信号的核心功能，封装了底层的系统调用，
//! 并提供了类型安全的 Rust API。
//!
//! # 设计理念
//!
//! - **类型安全**: 使用 Rust 的类型系统确保信号和目标的有效性
//! - **错误处理**: 将系统调用错误映射为语义化的错误类型
//! - **零成本抽象**: 编译后等同于直接调用 libc::kill()
//! - **可测试性**: 提供清晰的接口便于单元测试和集成测试
//!
//! # 核心功能
//!
//! - 向单个进程发送信号
//! - 向进程组发送信号
//! - 批量发送信号到多个目标
//! - 详细的错误报告
//!
//! # 使用示例
//!
//! ```ignore
//! use kill::sender::SignalSender;
//! use kill::types::{Signal, StandardSignal, Target};
//!
//! // 创建信号发送器
//! let sender = SignalSender::new();
//!
//! // 发送 SIGTERM 到进程 1234
//! let target = Target::Process(1234);
//! let signal = Signal::Standard(StandardSignal::SIGTERM);
//! let result = sender.send(target, signal);
//!
//! match result.result {
//!     Ok(()) => println!("信号发送成功"),
//!     Err(e) => eprintln!("信号发送失败: {}", e),
//! }
//! ```
//!
//! # 批量发送示例
//!
//! ```ignore
//! use kill::sender::SignalSender;
//! use kill::types::{Signal, StandardSignal, Target};
//!
//! let sender = SignalSender::new();
//! let targets = vec![
//!     Target::Process(1234),
//!     Target::Process(5678),
//! ];
//! let signal = Signal::Standard(StandardSignal::SIGTERM);
//!
//! let results = sender.send_batch(&targets, signal);
//! for result in results {
//!     if result.is_failure() {
//!         eprintln!("发送到 {} 失败: {:?}", result.target, result.error());
//!     }
//! }
//! ```

use crate::types::{SendError, SendResult, Signal, Target};

/// 信号发送器
///
/// 该结构体提供了向进程发送信号的功能，封装了底层的 `libc::kill()` 系统调用。
///
/// # 设计说明
///
/// `SignalSender` 是一个零大小类型（ZST），不包含任何字段。这样设计的原因是：
/// - 信号发送是无状态的操作，不需要存储任何数据
/// - 零大小类型在编译后不占用任何内存空间
/// - 可以被编译器完全优化掉，实现零成本抽象
///
/// # 线程安全
///
/// `SignalSender` 是线程安全的，可以在多线程环境中使用。底层的 `kill()` 系统调用
/// 本身就是线程安全的。
///
/// # 示例
///
/// ```ignore
/// use kill::sender::SignalSender;
/// use kill::types::{Signal, StandardSignal, Target};
///
/// let sender = SignalSender::new();
/// let result = sender.send(
///     Target::Process(1234),
///     Signal::Standard(StandardSignal::SIGTERM),
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalSender;

impl SignalSender {
    /// 创建一个新的信号发送器
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::sender::SignalSender;
    ///
    /// let sender = SignalSender::new();
    /// ```
    #[inline]
    pub const fn new() -> Self {
        Self
    }
}

impl Default for SignalSender {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_sender_new() {
        let sender = SignalSender::new();
        assert_eq!(sender, SignalSender);
    }

    #[test]
    fn test_signal_sender_default() {
        let sender = SignalSender::default();
        assert_eq!(sender, SignalSender::new());
    }

    #[test]
    fn test_signal_sender_debug() {
        let sender = SignalSender::new();
        let debug_str = format!("{:?}", sender);
        assert_eq!(debug_str, "SignalSender");
    }

    #[test]
    fn test_signal_sender_clone() {
        let sender1 = SignalSender::new();
        let sender2 = sender1;
        assert_eq!(sender1, sender2);
    }

    #[test]
    fn test_signal_sender_copy() {
        let sender1 = SignalSender::new();
        let sender2 = sender1;
        // 验证 sender1 仍然可用（Copy trait）
        assert_eq!(sender1, sender2);
        assert_eq!(sender1, SignalSender::new());
    }
}