//! 动态命令执行器
//!
//! 负责执行动态命令并捕获多次输出迭代

use crate::dynamic_result::{CaptureConfig, DynamicCommandError, DynamicCommandResult};
use crate::iteration_parser::IterationParser;
use std::io::{Read, Write};
use std::os::unix::io::{AsRawFd, RawFd};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// 动态命令运行器
pub struct DynamicCommandRunner {
    /// 二进制文件名（例如："watch"、"top"）
    pub binary_name: String,
    /// 要尝试的系统二进制文件路径
    pub system_paths: Vec<String>,
}

impl DynamicCommandRunner {
    /// 创建新的动态命令运行器
    pub fn new(binary_name: &str) -> Self {
        Self {
            binary_name: binary_name.to_string(),
            system_paths: vec![
                format!("/usr/bin/{}", binary_name),
                format!("/bin/{}", binary_name),
                format!("/usr/sbin/{}", binary_name),
                format!("/sbin/{}", binary_name),
                binary_name.to_string(),
            ],
        }
    }

    /// 检查系统命令是否可用
    pub fn has_system_command(&self) -> bool {
        for path in &self.system_paths {
            if std::path::Path::new(path).exists()
                || Command::new(path).arg("--version").output().is_ok()
            {
                return true;
            }
        }
        false
    }

    /// 运行我们的实现
    pub fn run_our_dynamic(
        &self,
        args: &[&str],
        config: &CaptureConfig,
    ) -> Result<DynamicCommandResult, DynamicCommandError> {
        let bin_path =
            std::env::var(format!("CARGO_BIN_EXE_{}", self.binary_name)).unwrap_or_else(|_| {
                let mut path = std::env::current_exe().expect("无法获取当前可执行文件路径");
                path.pop();
                if path.ends_with("deps") {
                    path.pop();
                }
                path.push(&self.binary_name);
                path.to_string_lossy().to_string()
            });

        self.run_dynamic(&bin_path, args, config)
    }

    /// 运行系统实现
    pub fn run_system_dynamic(
        &self,
        args: &[&str],
        config: &CaptureConfig,
    ) -> Option<Result<DynamicCommandResult, DynamicCommandError>> {
        for path in &self.system_paths {
            // 检查命令是否存在
            if std::path::Path::new(path).exists()
                || Command::new(path).arg("--version").output().is_ok()
            {
                return Some(self.run_dynamic(path, args, config));
            }
        }
        None
    }

    /// 运行动态命令并捕获输出
    pub fn run_dynamic(
        &self,
        cmd: &str,
        args: &[&str],
        config: &CaptureConfig,
    ) -> Result<DynamicCommandResult, DynamicCommandError> {
        // 创建PTY
        let mut pty = PtyMaster::new().map_err(|e| DynamicCommandError::PtyError(e.to_string()))?;

        // 启动命令
        let child = self
            .spawn_with_pty(cmd, args, &pty)
            .map_err(|e| DynamicCommandError::FailedToStart(e.to_string()))?;

        // 使用ResourceGuard确保资源被清理
        let mut guard = ResourceGuard::new(child);

        // 捕获输出
        let result = self.capture_output(guard.child_mut(), &mut pty, config);

        // 显式终止子进程
        let _ = self.terminate_child(guard.child_mut());
        guard.mark_terminated();

        result
    }

    /// 使用PTY启动命令
    fn spawn_with_pty(
        &self,
        cmd: &str,
        args: &[&str],
        pty: &PtyMaster,
    ) -> std::io::Result<Child> {
        use std::os::unix::process::CommandExt;

        let slave_name = pty.slave_name()?;

        unsafe {
            Command::new(cmd)
                .args(args)
                .env("LANG", "C")
                .env("LC_ALL", "C")
                .env("TERM", "xterm")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .pre_exec(move || {
                    // 在子进程中打开slave端
                    let slave_fd = libc::open(
                        slave_name.as_ptr() as *const libc::c_char,
                        libc::O_RDWR,
                    );
                    if slave_fd < 0 {
                        return Err(std::io::Error::last_os_error());
                    }

                    // 创建新会话
                    if libc::setsid() < 0 {
                        libc::close(slave_fd);
                        return Err(std::io::Error::last_os_error());
                    }

                    // 设置controlling terminal
                    #[cfg(target_os = "linux")]
                    {
                        if libc::ioctl(slave_fd, libc::TIOCSCTTY, 0) < 0 {
                            libc::close(slave_fd);
                            return Err(std::io::Error::last_os_error());
                        }
                    }

                    // 重定向标准流到slave
                    if libc::dup2(slave_fd, libc::STDIN_FILENO) < 0
                        || libc::dup2(slave_fd, libc::STDOUT_FILENO) < 0
                        || libc::dup2(slave_fd, libc::STDERR_FILENO) < 0
                    {
                        libc::close(slave_fd);
                        return Err(std::io::Error::last_os_error());
                    }

                    libc::close(slave_fd);
                    Ok(())
                })
                .spawn()
        }
    }

    /// 捕获命令输出
    fn capture_output(
        &self,
        child: &mut Child,
        pty: &mut PtyMaster,
        config: &CaptureConfig,
    ) -> Result<DynamicCommandResult, DynamicCommandError> {
        let mut result = DynamicCommandResult::new();
        let mut parser = IterationParser::new();
        let start_time = Instant::now();
        let mut last_output_time = Instant::now();

        // 设置非阻塞I/O
        pty.set_nonblocking(true)
            .map_err(|e| DynamicCommandError::IoError(e.to_string()))?;

        let mut buffer = [0u8; 4096];

        loop {
            // 检查总超时
            if start_time.elapsed() >= config.timeout {
                result.timed_out = true;
                break;
            }

            // 检查最大捕获时长
            if start_time.elapsed() >= config.max_duration {
                break;
            }

            // 检查最大迭代次数
            if let Some(max_iter) = config.max_iterations {
                if result.iteration_count() >= max_iter {
                    result.max_iterations_reached = true;
                    break;
                }
            }

            // 检查子进程是否退出
            match child.try_wait() {
                Ok(Some(status)) => {
                    // 进程已退出，读取剩余输出
                    self.read_remaining_output(pty, &mut parser, &mut result);
                    result.exit_code = status.code();

                    // 如果没有捕获到任何迭代，这可能是意外退出
                    if result.iteration_count() == 0 {
                        return Err(DynamicCommandError::UnexpectedExit {
                            exit_code: status.code().unwrap_or(-1),
                            partial_output: result.iterations.clone(),
                        });
                    }
                    break;
                }
                Ok(None) => {
                    // 进程仍在运行
                }
                Err(e) => {
                    return Err(DynamicCommandError::IoError(format!(
                        "检查进程状态失败: {}",
                        e
                    )));
                }
            }

            // 尝试读取输出
            match pty.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    last_output_time = Instant::now();

                    // 处理输出并检查是否有完成的迭代
                    let iterations = parser.process_output(&buffer[..n]);
                    for (raw, parsed) in iterations {
                        let raw_str = String::from_utf8_lossy(&raw).to_string();
                        result.add_iteration(raw_str, parsed);

                        // 检查是否达到最大迭代次数
                        if let Some(max_iter) = config.max_iterations {
                            if result.iteration_count() >= max_iter {
                                result.max_iterations_reached = true;
                                break;
                            }
                        }
                    }
                }
                Ok(_) => {
                    // 没有数据可读

                    // 检查迭代间隔超时
                    if last_output_time.elapsed() >= config.iteration_timeout {
                        // 完成当前迭代
                        if let Some((raw, parsed)) = parser.finish_current_iteration() {
                            let raw_str = String::from_utf8_lossy(&raw).to_string();
                            result.add_iteration(raw_str, parsed);
                        }
                        break;
                    }

                    // 短暂休眠避免忙等待
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    // 没有数据可读，继续等待

                    // 检查迭代间隔超时
                    if last_output_time.elapsed() >= config.iteration_timeout {
                        // 完成当前迭代
                        if let Some((raw, parsed)) = parser.finish_current_iteration() {
                            let raw_str = String::from_utf8_lossy(&raw).to_string();
                            result.add_iteration(raw_str, parsed);
                        }
                        break;
                    }

                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    return Err(DynamicCommandError::IoError(format!("读取输出失败: {}", e)));
                }
            }
        }

        // 如果还有未完成的迭代，完成它
        if let Some((raw, parsed)) = parser.finish_current_iteration() {
            let raw_str = String::from_utf8_lossy(&raw).to_string();
            result.add_iteration(raw_str, parsed);
        }

        result.total_duration = start_time.elapsed();
        Ok(result)
    }

    /// 读取剩余输出
    fn read_remaining_output(
        &self,
        pty: &mut PtyMaster,
        parser: &mut IterationParser,
        result: &mut DynamicCommandResult,
    ) {
        let mut buffer = [0u8; 4096];
        let timeout = Duration::from_millis(100);
        let start = Instant::now();

        while start.elapsed() < timeout {
            match pty.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    let iterations = parser.process_output(&buffer[..n]);
                    for (raw, parsed) in iterations {
                        let raw_str = String::from_utf8_lossy(&raw).to_string();
                        result.add_iteration(raw_str, parsed);
                    }
                }
                _ => break,
            }
        }
    }

    /// 优雅终止子进程
    fn terminate_child(&self, child: &mut Child) -> std::io::Result<()> {
        let pid = child.id() as i32;

        // 首先尝试SIGTERM
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }

        // 等待100ms
        let timeout = Duration::from_millis(100);
        let start = Instant::now();

        while start.elapsed() < timeout {
            if let Ok(Some(_)) = child.try_wait() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        // 如果还没退出，使用SIGKILL
        unsafe {
            libc::kill(pid, libc::SIGKILL);
        }

        // 等待进程退出
        let _ = child.wait();
        Ok(())
    }
}

/// PTY Master端封装
struct PtyMaster {
    fd: RawFd,
    slave_name: std::ffi::CString,
}

impl PtyMaster {
    /// 创建新的PTY
    fn new() -> std::io::Result<Self> {
        unsafe {
            // 打开 /dev/ptmx
            let master_fd = libc::open(
                b"/dev/ptmx\0".as_ptr() as *const libc::c_char,
                libc::O_RDWR | libc::O_NOCTTY,
            );

            if master_fd < 0 {
                return Err(std::io::Error::last_os_error());
            }

            // 解锁slave端
            if libc::grantpt(master_fd) < 0 {
                libc::close(master_fd);
                return Err(std::io::Error::last_os_error());
            }

            if libc::unlockpt(master_fd) < 0 {
                libc::close(master_fd);
                return Err(std::io::Error::last_os_error());
            }

            // 获取slave名称
            let slave_name_ptr = libc::ptsname(master_fd);
            if slave_name_ptr.is_null() {
                libc::close(master_fd);
                return Err(std::io::Error::last_os_error());
            }

            let slave_name = std::ffi::CStr::from_ptr(slave_name_ptr).to_owned();

            Ok(Self {
                fd: master_fd,
                slave_name,
            })
        }
    }

    /// 获取slave名称
    fn slave_name(&self) -> std::io::Result<std::ffi::CString> {
        Ok(self.slave_name.clone())
    }

    /// 设置非阻塞模式
    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        unsafe {
            let flags = libc::fcntl(self.fd, libc::F_GETFL);
            if flags < 0 {
                return Err(std::io::Error::last_os_error());
            }

            let new_flags = if nonblocking {
                flags | libc::O_NONBLOCK
            } else {
                flags & !libc::O_NONBLOCK
            };

            if libc::fcntl(self.fd, libc::F_SETFL, new_flags) < 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl Read for PtyMaster {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        unsafe {
            let n = libc::read(self.fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len());
            if n < 0 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(n as usize)
            }
        }
    }
}

impl Write for PtyMaster {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        unsafe {
            let n = libc::write(self.fd, buf.as_ptr() as *const libc::c_void, buf.len());
            if n < 0 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(n as usize)
            }
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl AsRawFd for PtyMaster {
    fn as_raw_fd(&self) -> RawFd {
        self.fd
    }
}

impl Drop for PtyMaster {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.fd);
        }
    }
}

/// 资源守护者，确保子进程在任何情况下都被清理
struct ResourceGuard {
    child: Child,
    terminated: bool,
}

impl ResourceGuard {
    fn new(child: Child) -> Self {
        Self {
            child,
            terminated: false,
        }
    }

    /// 获取子进程的可变引用
    fn child_mut(&mut self) -> &mut Child {
        &mut self.child
    }

    /// 标记子进程已被终止
    fn mark_terminated(&mut self) {
        self.terminated = true;
    }
}

impl Drop for ResourceGuard {
    fn drop(&mut self) {
        if !self.terminated {
            // 确保子进程被终止
            let pid = self.child.id() as i32;
            
            // 尝试SIGTERM
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
            
            // 等待短暂时间
            let timeout = Duration::from_millis(50);
            let start = Instant::now();
            
            while start.elapsed() < timeout {
                if let Ok(Some(_)) = self.child.try_wait() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            
            // 强制终止
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
            
            // 等待进程退出以避免僵尸进程
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_command_runner_new() {
        let runner = DynamicCommandRunner::new("watch");
        assert_eq!(runner.binary_name, "watch");
        assert_eq!(runner.system_paths.len(), 5);
    }

    #[test]
    fn test_pty_master_creation() {
        let pty = PtyMaster::new();
        assert!(pty.is_ok());
    }

    #[test]
    fn test_pty_master_slave_name() {
        let pty = PtyMaster::new().unwrap();
        let slave_name = pty.slave_name();
        assert!(slave_name.is_ok());
        let name = slave_name.unwrap();
        let name_str = name.to_string_lossy();
        assert!(name_str.starts_with("/dev/pts/") || name_str.starts_with("/dev/pty"));
    }

    #[test]
    fn test_pty_master_set_nonblocking() {
        let pty = PtyMaster::new().unwrap();
        assert!(pty.set_nonblocking(true).is_ok());
        assert!(pty.set_nonblocking(false).is_ok());
    }

    #[test]
    fn test_resource_guard_terminates_child() {
        use std::process::Command;
        
        // 启动一个长时间运行的进程
        let child = Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("Failed to spawn sleep");
        
        let pid = child.id();
        
        // 创建ResourceGuard
        {
            let _guard = ResourceGuard::new(child);
            // guard在这里被drop
        }
        
        // 验证进程已被终止
        std::thread::sleep(Duration::from_millis(100));
        
        // 尝试发送信号0来检查进程是否存在
        let result = unsafe { libc::kill(pid as i32, 0) };
        
        // 如果进程不存在，kill返回-1且errno为ESRCH
        assert_eq!(result, -1);
    }

    #[test]
    fn test_resource_guard_marked_terminated() {
        use std::process::Command;
        
        // 启动一个短时间运行的进程
        let child = Command::new("echo")
            .arg("test")
            .spawn()
            .expect("Failed to spawn echo");
        
        let mut guard = ResourceGuard::new(child);
        
        // 手动终止并标记
        let _ = guard.child_mut().wait();
        guard.mark_terminated();
        
        // guard被drop时不应该尝试再次终止
        drop(guard);
        
        // 测试通过表示没有panic
    }
}
