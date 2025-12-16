//! 信号发送功能
//!
//! 定义信号发送器，用于向进程发送信号。

use crate::error::SkillError;
use crate::types::Signal;

/// 信号发送结果
#[derive(Debug)]
pub struct SendResult {
    /// 进程 ID
    pub pid: i32,
    /// 发送结果
    pub result: Result<(), SkillError>,
}

impl SendResult {
    /// 创建成功结果
    pub fn success(pid: i32) -> Self {
        Self {
            pid,
            result: Ok(()),
        }
    }

    /// 创建失败结果
    pub fn failure(pid: i32, error: SkillError) -> Self {
        Self {
            pid,
            result: Err(error),
        }
    }

    /// 是否成功
    pub fn is_success(&self) -> bool {
        self.result.is_ok()
    }

    /// 是否失败
    pub fn is_failure(&self) -> bool {
        self.result.is_err()
    }
}

/// 信号发送器
///
/// 该结构体提供了向进程发送信号的功能，封装了底层的 `libc::kill()` 系统调用。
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
    /// * `Err(SkillError)` - 信号发送失败
    ///
    /// # 错误
    ///
    /// * `SkillError::PermissionDenied` - 没有权限发送信号
    /// * `SkillError::NoSuchProcess` - 进程不存在
    pub fn send(&self, pid: i32, signal: Signal) -> Result<(), SkillError> {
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

    /// 批量发送信号到多个进程
    ///
    /// 向多个进程发送相同的信号，收集每个进程的发送结果。
    ///
    /// # 参数
    ///
    /// * `pids` - 目标进程 ID 列表
    /// * `signal` - 要发送的信号
    /// * `verbose` - 是否输出详细信息
    ///
    /// # 返回值
    ///
    /// 返回每个进程的发送结果列表
    pub fn send_all(&self, pids: &[i32], signal: Signal, verbose: bool) -> Vec<SendResult> {
        pids.iter()
            .map(|&pid| {
                let result = self.send(pid, signal);
                if verbose {
                    match &result {
                        Ok(()) => {
                            eprintln!("skill: sending signal {} to pid {}", signal.name, pid);
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                        }
                    }
                }
                match result {
                    Ok(()) => SendResult::success(pid),
                    Err(e) => SendResult::failure(pid, e),
                }
            })
            .collect()
    }

    /// 将 errno 映射为 SkillError
    fn map_errno(errno: i32, pid: i32) -> SkillError {
        match errno {
            libc::ESRCH => SkillError::NoSuchProcess { pid },
            libc::EPERM => SkillError::PermissionDenied { pid },
            _ => {
                // 其他错误作为 I/O 错误处理
                SkillError::Io(std::io::Error::from_raw_os_error(errno))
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
        // 使用无害信号测试
        let signal = harmless_signal();

        let result = sender.send(nonexistent_pid, signal);

        assert!(result.is_err());
        match result {
            Err(SkillError::NoSuchProcess { pid }) => {
                assert_eq!(pid, nonexistent_pid);
            }
            _ => panic!("应该返回 NoSuchProcess 错误"),
        }
    }

    #[test]
    fn test_send_to_init_process_with_harmless_signal() {
        // 尝试发送无害信号到 init 进程（PID 1）
        // 除非以 root 运行，否则应该失败
        let sender = SignalSender::new();
        let signal = harmless_signal();

        let result = sender.send(1, signal);

        // 如果不是 root，应该返回 PermissionDenied
        // 如果是 root，SIGCONT 对 init 进程无害
        match result {
            Ok(()) => {
                // 如果是 root，可能成功，这是可以接受的
            }
            Err(SkillError::PermissionDenied { .. })
            | Err(SkillError::NoSuchProcess { .. }) => {
                // 预期的错误
            }
            Err(e) => panic!("意外的错误类型: {:?}", e),
        }
    }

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
    fn test_send_all_with_verbose() {
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = harmless_signal();

        // verbose 模式下测试
        let results = sender.send_all(&[pid], signal, true);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(results.len(), 1);
        assert!(results[0].is_success());
    }

    #[test]
    fn test_send_result_success() {
        let result = SendResult::success(1234);
        assert!(result.is_success());
        assert!(!result.is_failure());
        assert_eq!(result.pid, 1234);
    }

    #[test]
    fn test_send_result_failure() {
        let result = SendResult::failure(1234, SkillError::NoSuchProcess { pid: 1234 });
        assert!(!result.is_success());
        assert!(result.is_failure());
        assert_eq!(result.pid, 1234);
    }

    #[test]
    fn test_map_errno_esrch() {
        let error = SignalSender::map_errno(libc::ESRCH, 1234);
        match error {
            SkillError::NoSuchProcess { pid } => {
                assert_eq!(pid, 1234);
            }
            _ => panic!("应该是 NoSuchProcess 错误"),
        }
    }

    #[test]
    fn test_map_errno_eperm() {
        let error = SignalSender::map_errno(libc::EPERM, 1234);
        match error {
            SkillError::PermissionDenied { pid } => {
                assert_eq!(pid, 1234);
            }
            _ => panic!("应该是 PermissionDenied 错误"),
        }
    }

    #[test]
    fn test_map_errno_other() {
        let error = SignalSender::map_errno(libc::EIO, 1234);
        match error {
            SkillError::Io(_) => {
                // 预期的错误类型
            }
            _ => panic!("应该是 Io 错误"),
        }
    }

    #[test]
    fn test_send_sigterm_to_test_process() {
        // 测试发送 SIGTERM 到专门创建的测试进程
        // 这是安全的，因为我们控制这个进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let sender = SignalSender::new();
        let signal = Signal::default(); // SIGTERM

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
}
