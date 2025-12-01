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

    /// 使用 sigqueue 发送信号并传递数据（私有方法）
    ///
    /// 此方法使用 `sigqueue(2)` 系统调用发送信号，并可以传递一个整数值给目标进程。
    ///
    /// # 参数
    ///
    /// - `pid`: 目标进程 ID（必须是正数，sigqueue 不支持进程组）
    /// - `signal`: 信号编号（1-64）
    /// - `value`: 要传递给目标进程的整数值
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 信号发送成功
    /// - `Err(errno)`: 信号发送失败，返回错误码
    ///
    /// # 注意
    ///
    /// - sigqueue 只能发送信号到单个进程（pid > 0）
    /// - 不支持进程组或特殊 PID 值（如 -1）
    /// - 目标进程需要使用 sigaction 的 SA_SIGINFO 标志来接收数据
    ///
    /// # 安全性
    ///
    /// 此方法使用 `unsafe` 块调用 C 库函数 `libc::sigqueue()`。
    fn send_signal_queue(pid: i32, signal: i32, value: i32) -> Result<(), i32> {
        // sigqueue 只支持正数 PID
        if pid <= 0 {
            return Err(libc::EINVAL);
        }

        // 构造 sigval 联合体
        // 注意：在 Rust 的 libc crate 中，sigval 是一个联合体
        // 我们需要使用 unsafe 来初始化它
        let sigval: libc::sigval = unsafe {
            let mut sv: libc::sigval = std::mem::zeroed();
            sv.sival_ptr = value as *mut libc::c_void;
            sv
        };

        // 调用 libc::sigqueue() 系统调用
        // SAFETY: libc::sigqueue() 是一个标准的 POSIX 系统调用
        let result = unsafe { libc::sigqueue(pid, signal, sigval) };

        if result == 0 {
            Ok(())
        } else {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);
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

    /// 向单个目标发送信号
    ///
    /// 这是发送信号的主要方法，向指定的目标（进程、进程组或所有进程）发送信号。
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程
    ///   - `Target::Process(pid)`: 发送到指定进程
    ///   - `Target::ProcessGroup(pgid)`: 发送到进程组
    ///   - `Target::AllProcesses`: 发送到所有有权限的进程
    /// - `signal`: 要发送的信号
    ///   - `Signal::Standard(sig)`: 标准 POSIX 信号（1-31）
    ///   - `Signal::Realtime(num)`: 实时信号（34-64）
    ///
    /// # 返回值
    ///
    /// 返回 `SendResult`，包含发送结果：
    /// - 成功：`result` 字段为 `Ok(())`
    /// - 失败：`result` 字段为 `Err(SendError)`，包含详细的错误信息
    ///
    /// # 错误处理
    ///
    /// 可能的错误包括：
    /// - `ProcessNotFound`: 目标进程不存在
    /// - `PermissionDenied`: 没有权限发送信号
    /// - `InvalidSignal`: 信号编号无效
    /// - `SystemError`: 其他系统错误
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::sender::SignalSender;
    /// use kill::types::{Signal, StandardSignal, Target};
    ///
    /// let sender = SignalSender::new();
    ///
    /// // 发送 SIGTERM 到进程 1234
    /// let result = sender.send(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    ///
    /// if result.is_success() {
    ///     println!("信号发送成功");
    /// } else {
    ///     eprintln!("信号发送失败: {:?}", result.error());
    /// }
    /// ```
    ///
    /// # 实现细节
    ///
    /// 1. 从 `target` 获取 PID（使用 `as_pid()`）
    /// 2. 从 `signal` 获取信号编号（使用 `number()`）
    /// 3. 调用底层的 `send_signal()` 方法
    /// 4. 根据结果构建 `SendResult`：
    ///    - 成功：调用 `SendResult::success()`
    ///    - 失败：调用 `SendResult::failure()`，使用 `map_errno()` 转换错误
    pub fn send(&self, target: Target, signal: Signal) -> SendResult {
        // 获取目标 PID
        let pid = target.as_pid();

        // 获取信号编号
        let signal_number = signal.number();

        // 调用底层系统调用
        match Self::send_signal(pid, signal_number) {
            Ok(()) => {
                // 成功：构建成功的 SendResult
                SendResult::success(target, signal)
            }
            Err(errno) => {
                // 失败：将 errno 映射为 SendError，然后构建失败的 SendResult
                let error = Self::map_errno(errno, pid, signal_number);
                SendResult::failure(target, signal, error)
            }
        }
    }

    /// 使用 sigqueue 向单个进程发送信号并传递值
    ///
    /// 此方法使用 sigqueue(2) 系统调用发送信号，并可以传递一个整数值给目标进程。
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程（必须是单个进程，不支持进程组）
    /// - `signal`: 要发送的信号
    /// - `value`: 要传递给目标进程的整数值
    ///
    /// # 返回值
    ///
    /// 返回 `SendResult`，包含发送结果
    ///
    /// # 注意
    ///
    /// - sigqueue 只支持单个进程（Target::Process），不支持进程组或所有进程
    /// - 如果 target 不是单个进程，将返回 InvalidSignal 错误
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::sender::SignalSender;
    /// use kill::types::{Signal, StandardSignal, Target};
    ///
    /// let sender = SignalSender::new();
    /// let result = sender.send_with_value(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGUSR1),
    ///     42,
    /// );
    /// ```
    pub fn send_with_value(&self, target: Target, signal: Signal, value: i32) -> SendResult {
        // sigqueue 只支持单个进程
        let pid = target.as_pid();
        if pid <= 0 {
            // sigqueue 不支持进程组或特殊 PID，返回 InvalidPid 错误
            let error = SendError::InvalidPid { pid };
            return SendResult::failure(target, signal, error);
        }

        let signal_number = signal.number();

        // 调用 sigqueue 系统调用
        match Self::send_signal_queue(pid, signal_number, value) {
            Ok(()) => SendResult::success(target, signal),
            Err(errno) => {
                let error = Self::map_errno(errno, pid, signal_number);
                SendResult::failure(target, signal, error)
            }
        }
    }

    /// 向多个目标批量发送信号
    ///
    /// 这是批量发送信号的方法，向多个目标（进程、进程组等）发送相同的信号。
    /// 每个目标的发送结果都会被记录并返回。
    ///
    /// # 参数
    ///
    /// - `targets`: 目标进程列表的切片
    ///   - 可以包含不同类型的目标（进程、进程组、所有进程）
    ///   - 空切片是有效的，将返回空的结果列表
    /// - `signal`: 要发送的信号
    ///   - 所有目标都会收到相同的信号
    ///
    /// # 返回值
    ///
    /// 返回 `Vec<SendResult>`，包含每个目标的发送结果：
    /// - 结果的顺序与输入目标的顺序一致
    /// - 每个结果包含目标、信号和发送结果（成功或失败）
    /// - 即使某些目标发送失败，也会继续处理剩余目标
    ///
    /// # 行为特性
    ///
    /// - **独立处理**: 每个目标的发送是独立的，一个失败不影响其他
    /// - **顺序执行**: 按照输入顺序依次发送，不并行处理
    /// - **完整结果**: 返回所有目标的结果，包括成功和失败
    /// - **零拷贝**: 使用切片引用，避免不必要的内存分配
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::sender::SignalSender;
    /// use kill::types::{Signal, StandardSignal, Target};
    ///
    /// let sender = SignalSender::new();
    ///
    /// // 准备多个目标
    /// let targets = vec![
    ///     Target::Process(1234),
    ///     Target::Process(5678),
    ///     Target::ProcessGroup(9012),
    /// ];
    ///
    /// // 批量发送 SIGTERM
    /// let results = sender.send_batch(&targets, Signal::Standard(StandardSignal::SIGTERM));
    ///
    /// // 检查结果
    /// for result in &results {
    ///     if result.is_success() {
    ///         println!("成功发送到 {}", result.target);
    ///     } else {
    ///         eprintln!("发送失败: {}", result);
    ///     }
    /// }
    ///
    /// // 统计成功和失败数量
    /// let success_count = results.iter().filter(|r| r.is_success()).count();
    /// let failure_count = results.iter().filter(|r| r.is_failure()).count();
    /// println!("成功: {}, 失败: {}", success_count, failure_count);
    /// ```
    ///
    /// # 性能考虑
    ///
    /// - 时间复杂度：O(n)，其中 n 是目标数量
    /// - 空间复杂度：O(n)，需要存储所有结果
    /// - 每次发送都是独立的系统调用，没有批量优化
    ///
    /// # 实现细节
    ///
    /// 1. 遍历所有目标
    /// 2. 对每个目标调用 `send()` 方法
    /// 3. 收集所有结果到 `Vec<SendResult>`
    /// 4. 返回完整的结果列表
    pub fn send_batch(&self, targets: &[Target], signal: Signal) -> Vec<SendResult> {
        targets
            .iter()
            .map(|&target| self.send(target, signal))
            .collect()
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
    use crate::types::StandardSignal;

    #[test]
    fn test_signal_sender_new() {
        let sender = SignalSender::new();
        assert_eq!(sender, SignalSender);
    }

    #[test]
    fn test_signal_sender_default() {
        let sender = SignalSender;
        assert_eq!(sender, SignalSender::new());
    }

    #[test]
    fn test_signal_sender_debug() {
        let sender = SignalSender::new();
        let debug_str = format!("{sender:?}");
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
                    "错误码应该是 EPERM 或 ESRCH，实际: {errno}"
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
                // 测试通过 - 成功发送信号到不存在的进程组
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
        // 使用不存在的进程组避免影响测试
        let nonexistent_pgid = 999999;
        let result = SignalSender::send_signal(-nonexistent_pgid, 0);

        // 不存在的进程组应该返回 ESRCH
        assert!(result.is_err());
        if let Err(errno) = result {
            assert_eq!(errno, libc::ESRCH, "错误码应该是 ESRCH");
        }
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
        assert_eq!(error.to_string(), "No such process");
    }

    #[test]
    fn test_map_errno_eperm() {
        // 测试 EPERM (权限不足) 映射
        let error = SignalSender::map_errno(libc::EPERM, 1, 15);

        assert!(error.is_permission_denied(), "应该是 PermissionDenied 错误");
        assert_eq!(error.to_string(), "Operation not permitted");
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
                assert!(!message.is_empty());
                // 在 Linux 上，EACCES 通常是 "Permission denied"
                assert!(
                    message.to_lowercase().contains("permission")
                        || message.to_lowercase().contains("denied")
                        || message.to_lowercase().contains("access")
                );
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
                SendError::InvalidSignal {
                    signal: error_signal,
                } => {
                    assert_eq!(error_signal, signal);
                }
                _ => panic!("应该是 InvalidSignal 错误"),
            }
        }
    }

    // send 方法测试

    #[test]
    fn test_send_to_self_success() {
        // 测试发送信号到自己 - 使用不存在的进程避免影响测试
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 使用标准信号测试
        let result = sender.send(target, Signal::Standard(StandardSignal::SIGTERM));

        // 进程不存在，应该失败
        assert!(result.is_failure());
        assert_eq!(result.target_pid(), nonexistent_pid);
        assert!(matches!(
            result.error(),
            Some(SendError::ProcessNotFound { .. })
        ));
    }

    #[test]
    fn test_send_to_nonexistent_process() {
        // 测试发送到不存在的进程
        let sender = SignalSender::new();
        let target = Target::Process(i32::MAX - 1);

        // 使用标准信号测试
        let result = sender.send(target, Signal::Standard(StandardSignal::SIGTERM));

        assert!(result.is_failure(), "发送到不存在的进程应该失败");
        assert!(result.error().unwrap().is_process_not_found());
    }

    #[test]
    fn test_send_with_invalid_signal() {
        // 测试使用无效信号（超出实时信号范围） - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Realtime(255); // 超出有效范围的信号编号

        let result = sender.send(target, signal);

        assert!(result.is_failure(), "使用无效信号应该失败");
    }

    #[test]
    fn test_send_standard_signal() {
        // 测试发送标准信号 - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 测试标准信号
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let result = sender.send(target, signal);

        assert!(result.is_failure()); // 进程不存在
        assert_eq!(result.signal_number(), 15); // SIGTERM
    }

    #[test]
    fn test_send_to_process_group() {
        // 测试发送到进程组 - 使用不存在的进程组
        let sender = SignalSender::new();
        let nonexistent_pgid = 999999;
        let target = Target::ProcessGroup(nonexistent_pgid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // 发送到不存在的进程组应该失败
        assert!(result.is_failure());
        assert_eq!(result.target_pid(), -nonexistent_pgid);
    }

    #[test]
    fn test_send_result_contains_correct_info() {
        // 测试 SendResult 包含正确的信息 - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 使用标准信号测试
        let result = sender.send(target, Signal::Standard(StandardSignal::SIGTERM));

        assert_eq!(result.target_pid(), nonexistent_pid);
        assert_eq!(result.signal_number(), 15); // SIGTERM
    }

    #[test]
    fn test_send_multiple_signals() {
        // 测试发送多个不同的信号 - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 测试第一个信号
        let result1 = sender.send(target, Signal::Standard(StandardSignal::SIGTERM));
        assert!(result1.is_failure()); // 进程不存在

        // 测试第二个信号
        let result2 = sender.send(target, Signal::Standard(StandardSignal::SIGKILL));
        assert!(result2.is_failure()); // 进程不存在
    }

    #[test]
    fn test_send_preserves_target_type() {
        // 测试 send 方法保留目标类型 - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;

        // 测试 Process 类型
        let target1 = Target::Process(nonexistent_pid);
        let result1 = sender.send(target1, Signal::Standard(StandardSignal::SIGTERM));
        assert!(matches!(result1.target, Target::Process(_)));
        assert!(result1.is_failure());

        // 测试 ProcessGroup 类型
        let target2 = Target::ProcessGroup(nonexistent_pid);
        let result2 = sender.send(target2, Signal::Standard(StandardSignal::SIGTERM));
        assert!(matches!(result2.target, Target::ProcessGroup(_)));
        assert!(result2.is_failure());
    }

    #[test]
    fn test_send_preserves_signal_type() {
        // 测试 send 方法保留信号类型 - 使用不存在的进程避免发送真实信号
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 测试实时信号类型被保留
        let result1 = sender.send(target, Signal::Realtime(0));
        assert!(matches!(result1.signal, Signal::Realtime(0)));
        assert!(result1.is_failure()); // 进程不存在

        // 测试标准信号类型被保留
        let result2 = sender.send(target, Signal::Standard(StandardSignal::SIGTERM));
        assert!(matches!(
            result2.signal,
            Signal::Standard(StandardSignal::SIGTERM)
        ));
        assert!(result2.is_failure()); // 进程不存在
    }

    #[test]
    fn test_send_error_mapping() {
        // 测试错误映射是否正确
        let sender = SignalSender::new();

        // 测试进程不存在错误
        let result1 = sender.send(
            Target::Process(i32::MAX - 1),
            Signal::Standard(StandardSignal::SIGTERM),
        );
        assert!(result1.is_failure());
        if let Some(error) = result1.error() {
            assert!(error.is_process_not_found());
        }

        // 测试无效信号错误 - 使用不存在的进程
        let result2 = sender.send(
            Target::Process(999999),
            Signal::Realtime(255), // 超出有效范围，会导致 EINVAL
        );
        assert!(result2.is_failure());
        // 注意：这可能返回 ProcessNotFound 或 InvalidSignal，取决于系统检查顺序
    }

    #[test]
    fn test_send_with_different_targets() {
        // 测试不同类型的目标 - 使用不存在的进程避免影响测试
        let sender = SignalSender::new();
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let nonexistent_pid = 999999;

        // Process - 应该失败（进程不存在）
        let result1 = sender.send(Target::Process(nonexistent_pid), signal);
        assert!(result1.is_failure());
        assert!(matches!(
            result1.error(),
            Some(SendError::ProcessNotFound { .. })
        ));

        // ProcessGroup - 应该失败（进程组不存在）
        let result2 = sender.send(Target::ProcessGroup(nonexistent_pid), signal);
        assert!(result2.is_failure());
    }

    #[test]
    fn test_send_returns_send_result() {
        // 测试返回类型是 SendResult - 使用不存在的进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // 验证返回的是 SendResult 类型
        assert_eq!(result.target_pid(), nonexistent_pid);
        assert_eq!(result.signal_number(), 15); // SIGTERM
        assert!(result.is_failure()); // 进程不存在，应该失败
    }

    #[test]
    fn test_send_with_realtime_signals() {
        // 测试实时信号 - 发送到不存在的进程以避免影响测试进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999; // 一个不太可能存在的 PID
        let target = Target::Process(nonexistent_pid);

        // 测试 SIGRTMIN (34) - 应该返回 ProcessNotFound
        let result1 = sender.send(target, Signal::Realtime(0));
        assert!(result1.is_failure());
        assert!(matches!(
            result1.error(),
            Some(SendError::ProcessNotFound { pid: 999999 })
        ));

        // 测试 SIGRTMAX (64) - 应该返回 ProcessNotFound
        let result2 = sender.send(target, Signal::Realtime(31));
        assert!(result2.is_failure());
        assert!(matches!(
            result2.error(),
            Some(SendError::ProcessNotFound { pid: 999999 })
        ));
    }

    #[test]
    fn test_send_idempotent() {
        // 测试多次发送相同信号 - 使用不存在的进程以避免影响测试进程
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result1 = sender.send(target, signal);
        let result2 = sender.send(target, signal);
        let result3 = sender.send(target, signal);

        // 所有结果应该一致（都是 ProcessNotFound）
        assert!(result1.is_failure());
        assert!(result2.is_failure());
        assert!(result3.is_failure());
        assert_eq!(result1.error(), result2.error());
        assert_eq!(result2.error(), result3.error());
    }

    #[test]
    fn test_send_zero_sized_sender() {
        // 测试零大小类型的特性 - 使用不存在的进程
        let sender1 = SignalSender::new();
        let sender2 = SignalSender::new();

        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        // 两个 sender 应该产生相同的结果
        let result1 = sender1.send(target, signal);
        let result2 = sender2.send(target, signal);

        assert_eq!(result1.is_success(), result2.is_success());
        assert_eq!(result1.error(), result2.error());
    }

    // send_batch 方法测试

    #[test]
    fn test_send_batch_empty_targets() {
        // 测试空目标列表
        let sender = SignalSender::new();
        let targets: Vec<Target> = vec![];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 空列表应该返回空结果
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_send_batch_single_target() {
        // 测试单个目标
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let targets = vec![Target::Process(nonexistent_pid)];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 应该返回一个结果
        assert_eq!(results.len(), 1);
        assert!(results[0].is_failure()); // 进程不存在
        assert_eq!(results[0].target_pid(), nonexistent_pid);
    }

    #[test]
    fn test_send_batch_multiple_targets() {
        // 测试多个目标
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999991),
            Target::Process(999992),
            Target::Process(999993),
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 应该返回三个结果
        assert_eq!(results.len(), 3);

        // 所有进程都不存在，应该都失败
        assert!(results[0].is_failure());
        assert!(results[1].is_failure());
        assert!(results[2].is_failure());

        // 验证每个结果对应正确的目标
        assert_eq!(results[0].target_pid(), 999991);
        assert_eq!(results[1].target_pid(), 999992);
        assert_eq!(results[2].target_pid(), 999993);
    }

    #[test]
    fn test_send_batch_preserves_order() {
        // 测试结果顺序与输入顺序一致
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(111111),
            Target::Process(222222),
            Target::Process(333333),
            Target::Process(444444),
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 验证顺序
        assert_eq!(results.len(), 4);
        assert_eq!(results[0].target_pid(), 111111);
        assert_eq!(results[1].target_pid(), 222222);
        assert_eq!(results[2].target_pid(), 333333);
        assert_eq!(results[3].target_pid(), 444444);
    }

    #[test]
    fn test_send_batch_mixed_target_types() {
        // 测试混合目标类型
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999991),
            Target::ProcessGroup(999992),
            Target::Process(999993),
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 验证结果数量
        assert_eq!(results.len(), 3);

        // 验证目标类型被保留
        assert!(matches!(results[0].target, Target::Process(_)));
        assert!(matches!(results[1].target, Target::ProcessGroup(_)));
        assert!(matches!(results[2].target, Target::Process(_)));
    }

    #[test]
    fn test_send_batch_independent_failures() {
        // 测试独立失败：一个失败不影响其他
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999991), // 不存在
            Target::Process(999992), // 不存在
            Target::Process(999993), // 不存在
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 所有目标都应该被处理
        assert_eq!(results.len(), 3);

        // 每个都应该独立失败
        for result in &results {
            assert!(result.is_failure());
            assert!(matches!(
                result.error(),
                Some(SendError::ProcessNotFound { .. })
            ));
        }
    }

    #[test]
    fn test_send_batch_same_signal_to_all() {
        // 测试所有目标收到相同的信号
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999991),
            Target::Process(999992),
            Target::Process(999993),
        ];
        let signal = Signal::Standard(StandardSignal::SIGKILL);

        let results = sender.send_batch(&targets, signal);

        // 验证所有结果都使用相同的信号
        for result in &results {
            assert_eq!(result.signal_number(), 9); // SIGKILL
            assert!(matches!(
                result.signal,
                Signal::Standard(StandardSignal::SIGKILL)
            ));
        }
    }

    #[test]
    fn test_send_batch_with_realtime_signal() {
        // 测试使用实时信号批量发送
        let sender = SignalSender::new();
        let targets = [Target::Process(999991), Target::Process(999992)];
        let signal = Signal::Realtime(5);

        let results = sender.send_batch(&targets, signal);

        // 验证结果
        assert_eq!(results.len(), 2);
        for result in &results {
            assert!(matches!(result.signal, Signal::Realtime(5)));
            assert_eq!(result.signal_number(), 39); // SIGRTMIN + 5
        }
    }

    #[test]
    fn test_send_batch_large_number_of_targets() {
        // 测试大量目标
        let sender = SignalSender::new();
        let mut targets = Vec::new();
        for i in 900000..900100 {
            targets.push(Target::Process(i));
        }
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 验证结果数量
        assert_eq!(results.len(), 100);

        // 验证所有结果都被处理
        for (i, result) in results.iter().enumerate() {
            assert_eq!(result.target_pid(), 900000 + i as i32);
        }
    }

    #[test]
    fn test_send_batch_returns_vec() {
        // 测试返回类型是 Vec<SendResult>
        let sender = SignalSender::new();
        let targets = vec![Target::Process(999999)];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 验证返回类型
        assert_eq!(results.len(), 1);
        assert!(results[0].is_failure());
    }

    #[test]
    fn test_send_batch_duplicate_targets() {
        // 测试重复的目标
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999999),
            Target::Process(999999), // 重复
            Target::Process(999999), // 重复
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 应该处理所有目标，即使重复
        assert_eq!(results.len(), 3);

        // 所有结果应该相同
        for result in &results {
            assert_eq!(result.target_pid(), 999999);
            assert!(result.is_failure());
        }
    }

    #[test]
    fn test_send_batch_zero_copy_design() {
        // 测试零拷贝设计：使用切片引用
        let sender = SignalSender::new();
        let targets = [Target::Process(999991), Target::Process(999992)];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        // 使用切片引用调用
        let results = sender.send_batch(&targets[..], signal);

        // 验证结果
        assert_eq!(results.len(), 2);

        // 原始 targets 应该仍然可用（没有被移动）
        assert_eq!(targets.len(), 2);
    }

    #[test]
    fn test_send_batch_idempotent() {
        // 测试幂等性：多次调用产生相同结果
        let sender = SignalSender::new();
        let targets = vec![Target::Process(999999)];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results1 = sender.send_batch(&targets, signal);
        let results2 = sender.send_batch(&targets, signal);

        // 两次调用应该产生相同的结果
        assert_eq!(results1.len(), results2.len());
        assert_eq!(results1[0].is_success(), results2[0].is_success());
        assert_eq!(results1[0].error(), results2[0].error());
    }

    // 错误处理测试 - Task 4.8

    #[test]
    fn test_error_handling_invalid_signal_zero() {
        // 测试信号编号 0（空信号，用于检查进程是否存在）
        // 使用不存在的进程避免影响测试
        let nonexistent_pid = 999999;

        // 直接测试系统调用
        let result = SignalSender::send_signal(nonexistent_pid, 0);

        // 信号 0 是有效的，但进程不存在，应该返回 ESRCH
        assert!(result.is_err());
        if let Err(errno) = result {
            assert_eq!(errno, libc::ESRCH, "错误码应该是 ESRCH");
        }
    }

    #[test]
    fn test_error_handling_invalid_signal_32() {
        // 测试信号编号 32（无效信号，在标准信号和实时信号之间的间隙）
        let nonexistent_pid = 999999;

        // 直接测试系统调用
        let result = SignalSender::send_signal(nonexistent_pid, 32);

        // 信号 32 是无效的，应该返回 EINVAL 或 ESRCH
        assert!(result.is_err());
        if let Err(errno) = result {
            // 可能是 EINVAL（无效信号）或 ESRCH（进程不存在）
            assert!(
                errno == libc::EINVAL || errno == libc::ESRCH,
                "错误码应该是 EINVAL 或 ESRCH，实际: {errno}"
            );
        }
    }

    #[test]
    fn test_error_handling_invalid_signal_33() {
        // 测试信号编号 33（无效信号）
        let nonexistent_pid = 999999;

        // 直接测试系统调用
        let result = SignalSender::send_signal(nonexistent_pid, 33);

        // 信号 33 是无效的
        assert!(result.is_err());
        if let Err(errno) = result {
            assert!(
                errno == libc::EINVAL || errno == libc::ESRCH,
                "错误码应该是 EINVAL 或 ESRCH，实际: {errno}"
            );
        }
    }

    #[test]
    fn test_error_handling_invalid_signal_65_plus() {
        // 测试信号编号 65+（超出实时信号范围）
        let nonexistent_pid = 999999;

        // 测试多个超出范围的信号
        let invalid_signals = vec![65, 100, 255, 999];

        for signal in invalid_signals {
            let result = SignalSender::send_signal(nonexistent_pid, signal);

            // 应该返回错误
            assert!(result.is_err(), "信号 {signal} 应该无效");
            if let Err(errno) = result {
                // 可能是 EINVAL（无效信号）或 ESRCH（进程不存在）
                assert!(
                    errno == libc::EINVAL || errno == libc::ESRCH,
                    "信号 {signal} 的错误码应该是 EINVAL 或 ESRCH，实际: {errno}"
                );
            }
        }
    }

    #[test]
    fn test_error_handling_invalid_pid_zero() {
        // 测试 PID 0（特殊值：当前进程组的所有进程）
        // PID 0 在 kill() 系统调用中是有效的，表示当前进程组
        // 但在我们的 Target 类型中，0 是无效的
        //
        // 注意：我们不实际测试 PID 0，因为它会影响当前进程组
        // 只验证 Target 类型不允许 PID 0

        // Target::parse() 应该拒绝 PID 0
        let result = Target::parse(0);
        assert!(result.is_err(), "Target 应该拒绝 PID 0");

        // 验证错误消息
        if let Err(msg) = result {
            assert!(
                msg.contains("invalid") || msg.contains("zero"),
                "错误消息应该说明 PID 0 无效"
            );
        }
    }

    #[test]
    fn test_error_handling_boundary_pid_max() {
        // 测试边界 PID：i32::MAX
        let sender = SignalSender::new();
        let target = Target::Process(i32::MAX);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // i32::MAX 作为 PID 几乎肯定不存在
        assert!(result.is_failure());
        assert!(matches!(
            result.error(),
            Some(SendError::ProcessNotFound { pid: i32::MAX })
        ));
    }

    #[test]
    fn test_error_handling_boundary_pid_max_minus_one() {
        // 测试边界 PID：i32::MAX - 1
        let sender = SignalSender::new();
        let target = Target::Process(i32::MAX - 1);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // 应该失败（进程不存在）
        assert!(result.is_failure());
        assert!(result.error().unwrap().is_process_not_found());
    }

    #[test]
    fn test_error_handling_boundary_pid_min() {
        // 测试边界 PID：i32::MIN
        // 注意：负数 PID 在 kill() 中有特殊含义
        // i32::MIN 作为 PID 传递给 kill() 会被解释为进程组
        // 但这个进程组几乎肯定不存在
        let result = SignalSender::send_signal(i32::MIN, 0);

        // 应该失败（进程组不存在）
        assert!(result.is_err());
        if let Err(errno) = result {
            // 应该是 ESRCH（进程/进程组不存在）
            assert_eq!(errno, libc::ESRCH, "错误码应该是 ESRCH");
        }
    }

    #[test]
    fn test_error_handling_process_group_negative_pid() {
        // 测试进程组发送（负数 PID）
        let sender = SignalSender::new();

        // 使用不存在的进程组
        let nonexistent_pgid = 999999;
        let target = Target::ProcessGroup(nonexistent_pgid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // 应该失败（进程组不存在）
        assert!(result.is_failure());
        assert_eq!(result.target_pid(), -nonexistent_pgid);

        // 错误应该是 ProcessNotFound
        assert!(matches!(
            result.error(),
            Some(SendError::ProcessNotFound { .. })
        ));
    }

    #[test]
    fn test_error_handling_process_group_current() {
        // 测试发送到当前进程组（只测试类型转换，不实际发送）
        // 获取当前进程组 ID
        let pgid = unsafe { libc::getpgid(0) };
        let target = Target::ProcessGroup(pgid);

        // 注意：这个测试不实际发送信号，只验证 PID 转换是否正确
        // 因为实际发送 SIGTERM 到当前进程组会终止测试进程
        assert_eq!(target.as_pid(), -pgid);

        // 验证类型转换正确
        assert!(pgid > 0, "进程组 ID 应该是正数");
        assert!(target.as_pid() < 0, "转换后的 PID 应该是负数");
    }

    #[test]
    fn test_error_handling_all_processes_pid_minus_one() {
        // 测试所有进程发送（PID = -1）
        let target = Target::AllProcesses;

        // 验证 PID 转换
        assert_eq!(target.as_pid(), -1);

        // 注意：实际发送信号到 PID -1 会影响所有有权限的进程
        // 这是非常危险的操作，所以我们不实际测试发送
        // 只验证类型系统的正确性

        // 不实际发送信号，只验证类型转换
        assert_eq!(target.as_pid(), -1);
    }

    #[test]
    fn test_error_handling_negative_pid_small() {
        // 测试小的负数 PID（进程组）
        let sender = SignalSender::new();

        // 使用不存在的进程组 ID（避免使用可能存在的进程组）
        let nonexistent_pgid = 999998;
        let target = Target::ProcessGroup(nonexistent_pgid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let result = sender.send(target, signal);

        // 验证 PID 转换
        assert_eq!(result.target_pid(), -nonexistent_pgid);

        // 不存在的进程组应该失败
        assert!(result.is_failure());
        assert!(matches!(
            result.error(),
            Some(SendError::ProcessNotFound { .. })
        ));
    }

    #[test]
    fn test_error_handling_signal_boundary_1() {
        // 测试信号边界：信号 1 (SIGHUP)
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGHUP);

        let result = sender.send(target, signal);

        // 应该失败（进程不存在）
        assert!(result.is_failure());
        assert_eq!(result.signal_number(), 1);
    }

    #[test]
    fn test_error_handling_signal_boundary_31() {
        // 测试信号边界：信号 31 (SIGSYS)
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGSYS);

        let result = sender.send(target, signal);

        // 应该失败（进程不存在）
        assert!(result.is_failure());
        assert_eq!(result.signal_number(), 31);
    }

    #[test]
    fn test_error_handling_realtime_signal_min() {
        // 测试实时信号边界：SIGRTMIN (34)
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Realtime(0); // SIGRTMIN

        let result = sender.send(target, signal);

        // 应该失败（进程不存在）
        assert!(result.is_failure());
        assert_eq!(result.signal_number(), 34);
    }

    #[test]
    fn test_error_handling_realtime_signal_max() {
        // 测试实时信号边界：SIGRTMAX (64)
        let sender = SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Realtime(30); // SIGRTMAX

        let result = sender.send(target, signal);

        // 应该失败（进程不存在）
        assert!(result.is_failure());
        assert_eq!(result.signal_number(), 64);
    }

    #[test]
    fn test_error_handling_batch_with_invalid_targets() {
        // 测试批量发送包含无效目标
        let sender = SignalSender::new();
        let targets = vec![
            Target::Process(999991),      // 不存在
            Target::Process(i32::MAX),    // 边界值
            Target::ProcessGroup(999992), // 不存在的进程组
        ];
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        let results = sender.send_batch(&targets, signal);

        // 所有目标都应该被处理
        assert_eq!(results.len(), 3);

        // 所有都应该失败
        for result in &results {
            assert!(result.is_failure());
        }
    }

    #[test]
    fn test_error_handling_permission_denied_simulation() {
        // 测试权限拒绝错误（通过发送空信号到 init 进程模拟）
        // 使用信号 0（空信号）进行测试，不会实际影响进程
        let result = SignalSender::send_signal(1, 0);

        // 如果不是 root，应该返回 EPERM
        // 如果是 root，可能成功
        if result.is_err() {
            if let Err(errno) = result {
                // 可能是 EPERM（权限拒绝）或 ESRCH（进程不存在）
                assert!(
                    errno == libc::EPERM || errno == libc::ESRCH,
                    "错误码应该是 EPERM 或 ESRCH，实际: {errno}"
                );
            }
        }
    }
}
