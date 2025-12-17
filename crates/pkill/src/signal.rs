//! 信号发送功能
//!
//! 定义信号发送器，用于向进程发送信号。
//! 封装 libc::kill() 和 libc::sigqueue() 系统调用。

use crate::error::PkillError;
use crate::types::Signal;

/// 信号发送结果
///
/// 记录向单个进程发送信号的结果。
#[derive(Debug)]
pub struct SendResult {
    /// 进程 ID
    pub pid: i32,
    /// 发送结果
    pub result: Result<(), PkillError>,
}

impl SendResult {
    /// 创建成功结果
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    pub fn success(pid: i32) -> Self {
        Self {
            pid,
            result: Ok(()),
        }
    }

    /// 创建失败结果
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    /// * `error` - 错误信息
    pub fn failure(pid: i32, error: PkillError) -> Self {
        Self {
            pid,
            result: Err(error),
        }
    }

    /// 是否成功
    ///
    /// # 返回值
    ///
    /// * `true` - 信号发送成功
    /// * `false` - 信号发送失败
    pub fn is_success(&self) -> bool {
        self.result.is_ok()
    }

    /// 是否失败
    ///
    /// # 返回值
    ///
    /// * `true` - 信号发送失败
    /// * `false` - 信号发送成功
    pub fn is_failure(&self) -> bool {
        self.result.is_err()
    }
}


/// 信号发送器
///
/// 封装 libc::kill() 和 libc::sigqueue() 系统调用，
/// 提供向进程发送信号的功能。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalSender;

impl SignalSender {
    /// 创建新的信号发送器
    pub fn new() -> Self {
        Self
    }

    /// 发送信号到指定进程
    ///
    /// 使用 libc::kill() 系统调用发送信号。
    ///
    /// # 参数
    ///
    /// * `pid` - 目标进程 ID
    /// * `signal` - 要发送的信号
    ///
    /// # 返回值
    ///
    /// * `Ok(())` - 信号发送成功
    /// * `Err(PkillError)` - 信号发送失败
    ///
    /// # 错误
    ///
    /// * `PkillError::PermissionDenied` - 没有权限发送信号
    /// * `PkillError::NoSuchProcess` - 进程不存在
    pub fn send(&self, pid: i32, signal: Signal) -> Result<(), PkillError> {
        let signal_number = signal.number;

        // 调用 libc::kill() 系统调用
        // SAFETY: libc::kill() 是一个标准的 POSIX 系统调用
        let result = unsafe { libc::kill(pid, signal_number) };

        if result == 0 {
            Ok(())
        } else {
            // 获取 errno
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);

            // 映射错误
            Err(Self::map_errno(errno, pid))
        }
    }

    /// 使用 sigqueue 发送信号并传递值
    ///
    /// 使用 libc::sigqueue() 系统调用发送信号，
    /// 可以附带一个整数值传递给信号处理器。
    ///
    /// # 参数
    ///
    /// * `pid` - 目标进程 ID
    /// * `signal` - 要发送的信号
    /// * `value` - 要传递的整数值
    ///
    /// # 返回值
    ///
    /// * `Ok(())` - 信号发送成功
    /// * `Err(PkillError)` - 信号发送失败
    ///
    /// # 错误
    ///
    /// * `PkillError::PermissionDenied` - 没有权限发送信号
    /// * `PkillError::NoSuchProcess` - 进程不存在
    pub fn send_with_value(&self, pid: i32, signal: Signal, value: i32) -> Result<(), PkillError> {
        let signal_number = signal.number;

        // 构造 sigval 联合体
        // libc 中 sigval 只有 sival_ptr 字段，需要将整数转换为指针
        // SAFETY: 这是标准的 POSIX sigqueue 用法，整数值通过指针传递
        let sigval = libc::sigval {
            sival_ptr: value as *mut libc::c_void,
        };

        // 调用 libc::sigqueue() 系统调用
        // SAFETY: libc::sigqueue() 是一个标准的 POSIX 系统调用
        let result = unsafe { libc::sigqueue(pid, signal_number, sigval) };

        if result == 0 {
            Ok(())
        } else {
            // 获取 errno
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);

            // 映射错误
            Err(Self::map_errno(errno, pid))
        }
    }

    /// 批量发送信号到多个进程
    ///
    /// 向多个进程发送相同的信号，收集每个进程的发送结果。
    ///
    /// # 参数
    ///
    /// * `pids` - 目标进程 ID 列表
    /// * `signal` - 要发送的信号
    /// * `echo` - 是否输出被信号影响的进程
    ///
    /// # 返回值
    ///
    /// 返回每个进程的发送结果列表
    pub fn send_all(&self, pids: &[i32], signal: Signal, echo: bool) -> Vec<SendResult> {
        pids.iter()
            .map(|&pid| {
                let result = self.send(pid, signal);
                if echo && result.is_ok() {
                    // 输出被信号影响的进程（仅成功时）
                    // 格式与原生 pkill -e 一致
                    println!("{} killed (pid {})", get_process_name(pid), pid);
                }
                match result {
                    Ok(()) => SendResult::success(pid),
                    Err(e) => {
                        // 输出错误信息到 stderr
                        eprintln!("{}", e);
                        SendResult::failure(pid, e)
                    }
                }
            })
            .collect()
    }

    /// 批量发送信号并传递值
    ///
    /// 使用 sigqueue 向多个进程发送相同的信号和值。
    ///
    /// # 参数
    ///
    /// * `pids` - 目标进程 ID 列表
    /// * `signal` - 要发送的信号
    /// * `value` - 要传递的整数值
    /// * `echo` - 是否输出被信号影响的进程
    ///
    /// # 返回值
    ///
    /// 返回每个进程的发送结果列表
    pub fn send_all_with_value(
        &self,
        pids: &[i32],
        signal: Signal,
        value: i32,
        echo: bool,
    ) -> Vec<SendResult> {
        pids.iter()
            .map(|&pid| {
                let result = self.send_with_value(pid, signal, value);
                if echo && result.is_ok() {
                    println!("{} killed (pid {})", get_process_name(pid), pid);
                }
                match result {
                    Ok(()) => SendResult::success(pid),
                    Err(e) => {
                        eprintln!("{}", e);
                        SendResult::failure(pid, e)
                    }
                }
            })
            .collect()
    }

    /// 将 errno 映射为 PkillError
    fn map_errno(errno: i32, pid: i32) -> PkillError {
        match errno {
            libc::ESRCH => PkillError::NoSuchProcess { pid },
            libc::EPERM => PkillError::PermissionDenied { pid },
            _ => {
                // 其他错误作为 I/O 错误处理
                PkillError::Io(std::io::Error::from_raw_os_error(errno))
            }
        }
    }
}

impl Default for SignalSender {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取进程名称
///
/// 从 /proc/[pid]/comm 读取进程名称。
/// 如果读取失败，返回 "?"。
fn get_process_name(pid: i32) -> String {
    std::fs::read_to_string(format!("/proc/{}/comm", pid))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "?".to_string())
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    /// 创建一个用于测试的子进程
    /// 使用 sleep 命令创建一个长时间运行的进程
    fn spawn_test_process() -> Child {
        Command::new("sleep")
            .arg("60")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("无法创建测试进程")
    }

    /// 获取无害信号 SIGCONT (18)
    /// SIGCONT 用于恢复暂停的进程，对正常运行的进程无影响
    fn harmless_signal() -> Signal {
        Signal::from_number(18).expect("SIGCONT 应该是有效信号")
    }

    // ==================== SendResult 测试 ====================

    #[test]
    fn test_send_result_success() {
        let result = SendResult::success(1234);
        assert!(result.is_success());
        assert!(!result.is_failure());
        assert_eq!(result.pid, 1234);
        assert!(result.result.is_ok());
    }

    #[test]
    fn test_send_result_failure() {
        let result = SendResult::failure(1234, PkillError::NoSuchProcess { pid: 1234 });
        assert!(!result.is_success());
        assert!(result.is_failure());
        assert_eq!(result.pid, 1234);
        assert!(result.result.is_err());
    }

    #[test]
    fn test_send_result_failure_permission_denied() {
        let result = SendResult::failure(5678, PkillError::PermissionDenied { pid: 5678 });
        assert!(result.is_failure());
        assert_eq!(result.pid, 5678);
    }

    // ==================== SignalSender 基本测试 ====================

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

    // ==================== send() 测试 ====================

    #[test]
    fn test_send_to_self_with_null_signal() {
        // 使用信号 0（空信号）测试，不会实际发送信号
        // 只是检查进程是否存在
        let sender = SignalSender::new();
        let pid = std::process::id() as i32;
        let signal = Signal {
            number: 0,
            name: "NULL",
        };

        // 发送信号 0 到自己应该成功
        let result = sender.send(pid, signal);
        assert!(result.is_ok(), "发送信号 0 到自身应该成功");
    }

    #[test]
    fn test_send_harmless_signal_to_test_process() {
        // 创建专门的测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;
        let sender = SignalSender::new();

        // 使用无害信号 SIGCONT 测试
        let signal = harmless_signal();
        let result = sender.send(pid, signal);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert!(result.is_ok(), "发送 SIGCONT 到测试进程应该成功");
    }

    #[test]
    fn test_send_to_nonexistent_process() {
        let sender = SignalSender::new();
        let nonexistent_pid = i32::MAX - 1;
        let signal = harmless_signal();

        let result = sender.send(nonexistent_pid, signal);

        assert!(result.is_err());
        match result {
            Err(PkillError::NoSuchProcess { pid }) => {
                assert_eq!(pid, nonexistent_pid);
            }
            _ => panic!("应该返回 NoSuchProcess 错误"),
        }
    }

    #[test]
    fn test_send_to_init_process_permission() {
        // 尝试发送无害信号到 init 进程（PID 1）
        // 除非以 root 运行，否则应该失败
        let sender = SignalSender::new();
        let signal = harmless_signal();

        let result = sender.send(1, signal);

        // 如果不是 root，应该返回 PermissionDenied
        // 如果是 root，SIGCONT 对 init 进程无害
        match result {
            Ok(()) => {
                // 如果是 root，可能成功
            }
            Err(PkillError::PermissionDenied { .. }) | Err(PkillError::NoSuchProcess { .. }) => {
                // 预期的错误
            }
            Err(e) => panic!("意外的错误类型: {:?}", e),
        }
    }

    #[test]
    fn test_send_sigterm_to_test_process() {
        // 测试发送 SIGTERM 到专门创建的测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = Signal::default_signal(); // SIGTERM

        let result = sender.send(pid, signal);

        // 等待进程终止
        let _ = child.wait();

        assert!(result.is_ok(), "发送 SIGTERM 到测试进程应该成功");
    }

    #[test]
    fn test_send_sigkill_to_test_process() {
        // 测试发送 SIGKILL 到专门创建的测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = Signal::from_number(9).expect("SIGKILL 应该有效");

        let result = sender.send(pid, signal);

        // 等待进程终止
        let _ = child.wait();

        assert!(result.is_ok(), "发送 SIGKILL 到测试进程应该成功");
    }

    // ==================== send_with_value() 测试 ====================

    #[test]
    fn test_send_with_value_to_test_process() {
        // 创建测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = harmless_signal();

        // 使用 sigqueue 发送信号
        let result = sender.send_with_value(pid, signal, 42);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert!(result.is_ok(), "使用 sigqueue 发送信号应该成功");
    }

    #[test]
    fn test_send_with_value_to_nonexistent_process() {
        let sender = SignalSender::new();
        let nonexistent_pid = i32::MAX - 1;
        let signal = harmless_signal();

        let result = sender.send_with_value(nonexistent_pid, signal, 42);

        assert!(result.is_err());
        match result {
            Err(PkillError::NoSuchProcess { pid }) => {
                assert_eq!(pid, nonexistent_pid);
            }
            _ => panic!("应该返回 NoSuchProcess 错误"),
        }
    }

    #[test]
    fn test_send_with_value_negative() {
        // 测试传递负值
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = harmless_signal();

        let result = sender.send_with_value(pid, signal, -100);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert!(result.is_ok(), "使用 sigqueue 发送负值应该成功");
    }

    // ==================== send_all() 测试 ====================

    #[test]
    fn test_send_all_empty() {
        let sender = SignalSender::new();
        let signal = harmless_signal();

        let results = sender.send_all(&[], signal, false);

        assert!(results.is_empty());
    }

    #[test]
    fn test_send_all_to_test_processes() {
        // 创建多个测试进程
        let mut children: Vec<Child> = (0..3).map(|_| spawn_test_process()).collect();
        let pids: Vec<i32> = children.iter().map(|c| c.id() as i32).collect();

        let sender = SignalSender::new();
        let signal = harmless_signal();

        let results = sender.send_all(&pids, signal, false);

        // 清理测试进程
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }

        assert_eq!(results.len(), 3);
        for result in &results {
            assert!(result.is_success(), "发送 SIGCONT 到测试进程应该成功");
        }
    }

    #[test]
    fn test_send_all_nonexistent_processes() {
        let sender = SignalSender::new();
        let pids = vec![i32::MAX - 1, i32::MAX - 2, i32::MAX - 3];
        let signal = harmless_signal();

        let results = sender.send_all(&pids, signal, false);

        assert_eq!(results.len(), 3);
        for result in &results {
            assert!(result.is_failure());
        }
    }

    #[test]
    fn test_send_all_mixed_processes() {
        // 创建一个真实的测试进程
        let mut child = spawn_test_process();
        let real_pid = child.id() as i32;
        let fake_pid = i32::MAX - 1;

        let sender = SignalSender::new();
        let signal = harmless_signal();

        let results = sender.send_all(&[real_pid, fake_pid], signal, false);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(results.len(), 2);
        // 第一个（真实进程）应该成功
        assert!(results[0].is_success());
        // 第二个（不存在的进程）应该失败
        assert!(results[1].is_failure());
    }

    #[test]
    fn test_send_all_with_echo() {
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = harmless_signal();

        // echo 模式下测试
        let results = sender.send_all(&[pid], signal, true);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(results.len(), 1);
        assert!(results[0].is_success());
    }

    // ==================== send_all_with_value() 测试 ====================

    #[test]
    fn test_send_all_with_value_empty() {
        let sender = SignalSender::new();
        let signal = harmless_signal();

        let results = sender.send_all_with_value(&[], signal, 42, false);

        assert!(results.is_empty());
    }

    #[test]
    fn test_send_all_with_value_to_test_processes() {
        let mut children: Vec<Child> = (0..2).map(|_| spawn_test_process()).collect();
        let pids: Vec<i32> = children.iter().map(|c| c.id() as i32).collect();

        let sender = SignalSender::new();
        let signal = harmless_signal();

        let results = sender.send_all_with_value(&pids, signal, 123, false);

        // 清理测试进程
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }

        assert_eq!(results.len(), 2);
        for result in &results {
            assert!(result.is_success());
        }
    }

    // ==================== map_errno() 测试 ====================

    #[test]
    fn test_map_errno_esrch() {
        let error = SignalSender::map_errno(libc::ESRCH, 1234);
        match error {
            PkillError::NoSuchProcess { pid } => {
                assert_eq!(pid, 1234);
            }
            _ => panic!("应该是 NoSuchProcess 错误"),
        }
    }

    #[test]
    fn test_map_errno_eperm() {
        let error = SignalSender::map_errno(libc::EPERM, 1234);
        match error {
            PkillError::PermissionDenied { pid } => {
                assert_eq!(pid, 1234);
            }
            _ => panic!("应该是 PermissionDenied 错误"),
        }
    }

    #[test]
    fn test_map_errno_other() {
        let error = SignalSender::map_errno(libc::EIO, 1234);
        match error {
            PkillError::Io(_) => {
                // 预期的错误类型
            }
            _ => panic!("应该是 Io 错误"),
        }
    }

    // ==================== get_process_name() 测试 ====================

    #[test]
    fn test_get_process_name_self() {
        let pid = std::process::id() as i32;
        let name = get_process_name(pid);
        // 当前进程名应该不为空
        assert!(!name.is_empty());
        assert_ne!(name, "?");
    }

    #[test]
    fn test_get_process_name_nonexistent() {
        let name = get_process_name(i32::MAX - 1);
        assert_eq!(name, "?");
    }

    #[test]
    fn test_get_process_name_test_process() {
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let name = get_process_name(pid);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(name, "sleep");
    }
}
