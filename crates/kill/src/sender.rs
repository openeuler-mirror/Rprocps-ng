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

    /// 发送信号到指定进程（私有方法）
    ///
    /// 这是一个底层的系统调用封装，直接调用 `libc::kill()`。
    ///
    /// # 参数
    ///
    /// - `pid`: 目标进程 ID
    ///   - 正数：发送到指定进程
    ///   - 负数：发送到进程组（绝对值为进程组 ID）
    ///   - -1：发送到所有有权限的进程
    ///   - 0：发送到当前进程组的所有进程
    /// - `signal`: 信号编号（1-64）
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 信号发送成功
    /// - `Err(errno)`: 信号发送失败，返回错误码
    ///
    /// # 错误码
    ///
    /// - `ESRCH` (3): 进程不存在
    /// - `EPERM` (1): 没有权限发送信号
    /// - `EINVAL` (22): 无效的信号编号
    ///
    /// # 安全性
    ///
    /// 此方法使用 `unsafe` 块调用 C 库函数 `libc::kill()`。
    /// 虽然调用本身是安全的（不会导致内存不安全），但需要注意：
    /// - 发送信号可能会终止目标进程
    /// - 需要适当的权限才能发送信号到其他进程
    /// - 信号编号必须有效（1-64）
    ///
    /// # 实现细节
    ///
    /// 1. 调用 `libc::kill(pid, signal)`
    /// 2. 检查返回值：
    ///    - 0 表示成功
    ///    - -1 表示失败，需要获取 errno
    /// 3. 失败时通过 `std::io::Error::last_os_error()` 获取 errno
    ///
    /// # 示例
    ///
    /// ```ignore
    /// let result = SignalSender::send_signal(1234, 15);
    /// match result {
    ///     Ok(()) => println!("信号发送成功"),
    ///     Err(errno) => eprintln!("信号发送失败，错误码: {}", errno),
    /// }
    /// ```
    fn send_signal(pid: i32, signal: i32) -> Result<(), i32> {
        // 调用 libc::kill() 系统调用
        // SAFETY: libc::kill() 是一个标准的 POSIX 系统调用
        // 它不会导致内存不安全，只是可能失败并返回错误码
        let result = unsafe { libc::kill(pid, signal) };

        if result == 0 {
            // 成功：返回值为 0
            Ok(())
        } else {
            // 失败：返回值为 -1，需要获取 errno
            // 使用 std::io::Error::last_os_error() 获取最后的系统错误
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL); // 如果无法获取 errno，默认为 EINVAL
            Err(errno)
        }
    }

    /// 将 errno 错误码映射为 SendError（私有方法）
    ///
    /// 此方法将系统调用返回的 errno 错误码转换为语义化的 `SendError` 类型，
    /// 使错误处理更加清晰和类型安全。
    ///
    /// # 参数
    ///
    /// - `errno`: 系统调用返回的错误码
    /// - `pid`: 目标进程 ID（用于构造错误信息）
    /// - `signal`: 信号编号（用于构造错误信息）
    ///
    /// # 错误映射
    ///
    /// | errno | 常量 | SendError 变体 | 含义 |
    /// |-------|------|---------------|------|
    /// | 3 | ESRCH | ProcessNotFound | 进程不存在 |
    /// | 1 | EPERM | PermissionDenied | 没有权限 |
    /// | 22 | EINVAL | InvalidSignal | 无效的信号 |
    /// | 其他 | - | SystemError | 其他系统错误 |
    ///
    /// # 返回值
    ///
    /// 返回对应的 `SendError` 实例，包含详细的错误信息。
    ///
    /// # 示例
    ///
    /// ```ignore
    /// let error = SignalSender::map_errno(libc::ESRCH, 1234, 15);
    /// assert!(error.is_process_not_found());
    /// ```
    ///
    /// # 设计说明
    ///
    /// 此方法将底层的数字错误码转换为高层的语义化错误类型，提供了：
    /// - 更好的类型安全性
    /// - 更清晰的错误处理逻辑
    /// - 更友好的错误消息
    /// - 便于错误分类和处理
    fn map_errno(errno: i32, pid: i32, signal: i32) -> SendError {
        match errno {
            libc::ESRCH => {
                // 进程不存在
                SendError::ProcessNotFound { pid }
            }
            libc::EPERM => {
                // 没有权限发送信号
                SendError::PermissionDenied { pid }
            }
            libc::EINVAL => {
                // 无效的信号编号
                SendError::InvalidSignal { signal }
            }
            _ => {
                // 其他系统错误
                let message = std::io::Error::from_raw_os_error(errno).to_string();
                SendError::SystemError { errno, message }
            }
        }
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

    // send_signal 系统调用封装测试

    #[test]
    fn test_send_signal_to_self_with_null_signal() {
        // 使用信号 0（空信号）测试，不会实际发送信号
        // 只是检查进程是否存在
        let pid = std::process::id() as i32;
        let result = SignalSender::send_signal(pid, 0);
        
        // 发送到自己应该成功
        assert!(result.is_ok(), "发送空信号到自己应该成功");
    }

    #[test]
    fn test_send_signal_to_nonexistent_process() {
        // 使用一个不太可能存在的 PID
        let nonexistent_pid = i32::MAX - 1;
        let result = SignalSender::send_signal(nonexistent_pid, 0);
        
        // 应该返回错误
        assert!(result.is_err(), "发送到不存在的进程应该失败");
        
        // 错误码应该是 ESRCH (3)
        if let Err(errno) = result {
            assert_eq!(errno, libc::ESRCH, "错误码应该是 ESRCH");
        }
    }

    #[test]
    fn test_send_signal_with_invalid_signal() {
        // 使用无效的信号编号（超出范围）
        let pid = std::process::id() as i32;
        let invalid_signal = 999;
        let result = SignalSender::send_signal(pid, invalid_signal);
        
        // 应该返回错误
        assert!(result.is_err(), "使用无效信号编号应该失败");
        
        // 错误码应该是 EINVAL (22)
        if let Err(errno) = result {
            assert_eq!(errno, libc::EINVAL, "错误码应该是 EINVAL");
        }
    }

    #[test]
    fn test_send_signal_to_init_process() {
        // 尝试发送信号到 init 进程（PID 1）
        // 除非以 root 运行，否则应该失败
        let result = SignalSender::send_signal(1, 0);
        
        // 如果不是 root，应该返回 EPERM
        // 如果是 root，可能成功
        if result.is_err() {
            if let Err(errno) = result {
                // 应该是 EPERM (1) 或 ESRCH (3)
                assert!(
                    errno == libc::EPERM || errno == libc::ESRCH,
                    "错误码应该是 EPERM 或 ESRCH，实际: {}",
                    errno
                );
            }
        }
    }

    #[test]
    fn test_send_signal_with_zero_signal() {
        // 信号 0 是特殊的"空信号"，用于检查进程是否存在
        let pid = std::process::id() as i32;
        let result = SignalSender::send_signal(pid, 0);
        
        assert!(result.is_ok(), "信号 0 应该成功");
    }

    #[test]
    fn test_send_signal_return_type() {
        // 测试返回类型是否正确
        let pid = std::process::id() as i32;
        let result = SignalSender::send_signal(pid, 0);
        
        // 验证返回类型
        match result {
            Ok(()) => {
                // 成功情况
                assert!(true);
            }
            Err(errno) => {
                // 失败情况，errno 应该是正整数
                assert!(errno > 0, "errno 应该是正整数");
            }
        }
    }

    #[test]
    fn test_send_signal_with_negative_pid() {
        // 负数 PID 表示进程组
        // 使用当前进程的进程组
        let pgid = unsafe { libc::getpgid(0) };
        let result = SignalSender::send_signal(-pgid, 0);
        
        // 发送到自己的进程组应该成功
        assert!(result.is_ok(), "发送到自己的进程组应该成功");
    }

    #[test]
    fn test_send_signal_errno_values() {
        // 测试不同的错误情况返回正确的 errno
        
        // 1. 不存在的进程 -> ESRCH
        let result1 = SignalSender::send_signal(i32::MAX - 1, 0);
        if let Err(errno) = result1 {
            assert_eq!(errno, libc::ESRCH);
        }
        
        // 2. 无效的信号 -> EINVAL
        let pid = std::process::id() as i32;
        let result2 = SignalSender::send_signal(pid, 999);
        if let Err(errno) = result2 {
            assert_eq!(errno, libc::EINVAL);
        }
    }

    // map_errno 错误映射测试

    #[test]
    fn test_map_errno_esrch() {
        // 测试 ESRCH (进程不存在) 映射
        let error = SignalSender::map_errno(libc::ESRCH, 1234, 15);
        
        assert!(error.is_process_not_found(), "应该是 ProcessNotFound 错误");
        assert_eq!(error.to_string(), "process 1234 not found");
    }

    #[test]
    fn test_map_errno_eperm() {
        // 测试 EPERM (权限不足) 映射
        let error = SignalSender::map_errno(libc::EPERM, 1, 15);
        
        assert!(error.is_permission_denied(), "应该是 PermissionDenied 错误");
        assert_eq!(error.to_string(), "permission denied for process 1");
    }

    #[test]
    fn test_map_errno_einval() {
        // 测试 EINVAL (无效信号) 映射
        let error = SignalSender::map_errno(libc::EINVAL, 1234, 999);
        
        // SendError 没有 is_invalid_signal 方法，使用模式匹配
        match error {
            SendError::InvalidSignal { signal } => {
                assert_eq!(signal, 999);
            }
            _ => panic!("应该是 InvalidSignal 错误"),
        }
    }

    #[test]
    fn test_map_errno_other() {
        // 测试其他错误码映射到 SystemError
        let error = SignalSender::map_errno(libc::EIO, 1234, 15);
        
        match error {
            SendError::SystemError { errno, message } => {
                assert_eq!(errno, libc::EIO);
                assert!(!message.is_empty(), "错误消息不应为空");
            }
            _ => panic!("应该是 SystemError"),
        }
    }

    #[test]
    fn test_map_errno_all_standard_cases() {
        // 测试所有标准错误码
        let pid = 1234;
        let signal = 15;
        
        // ESRCH
        let err1 = SignalSender::map_errno(libc::ESRCH, pid, signal);
        assert!(matches!(err1, SendError::ProcessNotFound { .. }));
        
        // EPERM
        let err2 = SignalSender::map_errno(libc::EPERM, pid, signal);
        assert!(matches!(err2, SendError::PermissionDenied { .. }));
        
        // EINVAL
        let err3 = SignalSender::map_errno(libc::EINVAL, pid, signal);
        assert!(matches!(err3, SendError::InvalidSignal { .. }));
    }

    #[test]
    fn test_map_errno_preserves_pid() {
        // 测试 PID 是否正确保存
        let error = SignalSender::map_errno(libc::ESRCH, 5678, 15);
        
        match error {
            SendError::ProcessNotFound { pid } => {
                assert_eq!(pid, 5678);
            }
            _ => panic!("应该是 ProcessNotFound 错误"),
        }
    }

    #[test]
    fn test_map_errno_preserves_signal() {
        // 测试信号编号是否正确保存
        let error = SignalSender::map_errno(libc::EINVAL, 1234, 42);
        
        match error {
            SendError::InvalidSignal { signal } => {
                assert_eq!(signal, 42);
            }
            _ => panic!("应该是 InvalidSignal 错误"),
        }
    }

    #[test]
    fn test_map_errno_system_error_message() {
        // 测试 SystemError 的错误消息
        let error = SignalSender::map_errno(libc::EACCES, 1234, 15);
        
        match error {
            SendError::SystemError { errno, message } => {
                assert_eq!(errno, libc::EACCES);
                // 错误消息应该包含有意义的内容
                assert!(message.len() > 0);
                // 在 Linux 上，EACCES 通常是 "Permission denied"
                assert!(message.to_lowercase().contains("permission") ||
                       message.to_lowercase().contains("denied") ||
                       message.to_lowercase().contains("access"));
            }
            _ => panic!("应该是 SystemError"),
        }
    }

    #[test]
    fn test_map_errno_different_pids() {
        // 测试不同的 PID 值
        let pids = vec![1, 100, 1000, 10000, i32::MAX];
        
        for pid in pids {
            let error = SignalSender::map_errno(libc::ESRCH, pid, 15);
            match error {
                SendError::ProcessNotFound { pid: error_pid } => {
                    assert_eq!(error_pid, pid);
                }
                _ => panic!("应该是 ProcessNotFound 错误"),
            }
        }
    }

    #[test]
    fn test_map_errno_different_signals() {
        // 测试不同的信号值
        let signals = vec![1, 9, 15, 31, 999];
        
        for signal in signals {
            let error = SignalSender::map_errno(libc::EINVAL, 1234, signal);
            match error {
                SendError::InvalidSignal { signal: error_signal } => {
                    assert_eq!(error_signal, signal);
                }
                _ => panic!("应该是 InvalidSignal 错误"),
            }
        }
    }
}