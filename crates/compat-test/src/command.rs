//! 命令执行相关类型
//!
//! 定义命令执行结果和命令运行器

use std::process::{Command, Output, Stdio};
use std::time::Duration;

/// 命令执行结果
#[derive(Debug, Clone)]
pub struct CommandResult {
    /// 标准输出
    pub stdout: String,
    /// 标准错误输出
    pub stderr: String,
    /// 退出码
    pub exit_code: i32,
}

impl CommandResult {
    /// 从 Output 创建 CommandResult
    pub fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }

    /// 创建新的 CommandResult
    pub fn new(stdout: String, stderr: String, exit_code: i32) -> Self {
        Self {
            stdout,
            stderr,
            exit_code,
        }
    }
}

/// 通用命令运行器，用于测试
pub struct CommandRunner {
    /// 二进制文件名（例如："w"、"kill"、"ps"）
    pub binary_name: String,
    /// 要尝试的系统二进制文件路径
    pub system_paths: Vec<String>,
}

impl CommandRunner {
    /// 创建新的命令运行器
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

    /// 运行我们的实现
    pub fn run_our(&self, args: &[&str]) -> CommandResult {
        self.run_our_with_timeout(args, None)
    }

    /// 运行我们的实现（带超时）
    pub fn run_our_with_timeout(&self, args: &[&str], timeout: Option<Duration>) -> CommandResult {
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

        if let Some(timeout_duration) = timeout {
            self.run_with_timeout(&bin_path, args, timeout_duration)
        } else {
            let output = Command::new(&bin_path)
                .args(args)
                .output()
                .expect("执行命令失败");
            CommandResult::from_output(output)
        }
    }

    /// 运行系统实现
    pub fn run_system(&self, args: &[&str]) -> Option<CommandResult> {
        self.run_system_with_timeout(args, None)
    }

    /// 运行系统实现（带超时）
    pub fn run_system_with_timeout(
        &self,
        args: &[&str],
        timeout: Option<Duration>,
    ) -> Option<CommandResult> {
        for path in &self.system_paths {
            if let Some(timeout_duration) = timeout {
                if let Ok(result) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.run_with_timeout(path, args, timeout_duration)
                })) {
                    return Some(result);
                }
            } else if let Ok(output) = Command::new(path)
                .args(args)
                .env("LANG", "C")
                .env("LC_ALL", "C")
                .output()
            {
                return Some(CommandResult::from_output(output));
            }
        }
        None
    }

    /// 带超时执行命令的辅助方法
    fn run_with_timeout(&self, cmd: &str, args: &[&str], timeout: Duration) -> CommandResult {
        use std::thread;

        let child = Command::new(cmd)
            .args(args)
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("启动命令失败");

        let child_id = child.id();

        // 在另一个线程中等待超时
        let timeout_thread = thread::spawn(move || {
            thread::sleep(timeout);
            // 超时后尝试终止进程
            unsafe {
                libc::kill(child_id as i32, libc::SIGTERM);
            }
            thread::sleep(Duration::from_millis(100));
            // 如果还没退出，强制杀死
            unsafe {
                libc::kill(child_id as i32, libc::SIGKILL);
            }
        });

        // 等待进程结束
        let output = child.wait_with_output().expect("等待命令完成失败");

        // 取消超时线程（如果进程已经结束）
        drop(timeout_thread);

        CommandResult::from_output(output)
    }

    /// 检查系统命令是否可用
    pub fn has_system_command(&self) -> bool {
        for path in &self.system_paths[..4] {
            // 检查 /usr/bin, /bin, /usr/sbin, /sbin
            if Command::new(path)
                .arg("--version")
                .env("LANG", "C")
                .env("LC_ALL", "C")
                .output()
                .is_ok()
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_result_new() {
        let result = CommandResult::new("stdout".to_string(), "stderr".to_string(), 0);
        assert_eq!(result.stdout, "stdout");
        assert_eq!(result.stderr, "stderr");
        assert_eq!(result.exit_code, 0);
    }

    #[test]
    fn test_command_runner_new() {
        let runner = CommandRunner::new("test");
        assert_eq!(runner.binary_name, "test");
        assert_eq!(runner.system_paths.len(), 5);
    }
}
