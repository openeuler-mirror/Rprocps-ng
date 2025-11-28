//! 测试公共模块
//!
//! 提供测试所需的共享工具和辅助函数

use std::process::{Child, Command, Output};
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

    /// 检查命令是否成功
    pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// 检查命令是否失败
    pub fn is_failure(&self) -> bool {
        self.exit_code != 0
    }
}

/// 运行 kill 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
pub fn run_kill_command(args: &[&str]) -> CommandResult {
    // 获取 kill 二进制文件路径
    let kill_bin = std::env::var("CARGO_BIN_EXE_kill").unwrap_or_else(|_| {
        // 如果环境变量不存在，尝试使用相对路径
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop(); // 移除测试可执行文件名
        if path.ends_with("deps") {
            path.pop(); // 移除 deps 目录
        }
        path.push("kill");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&kill_bin)
        .args(args)
        .output()
        .expect("Failed to execute kill command");

    CommandResult::from_output(output)
}

/// 运行系统原生 kill 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 kill 命令则返回 None
pub fn run_system_kill_command(args: &[&str]) -> Option<CommandResult> {
    // 尝试使用系统的 kill 命令
    let output = Command::new("/bin/kill")
        .args(args)
        .output()
        .ok()?;

    Some(CommandResult::from_output(output))
}

/// 断言输出包含指定字符串
///
/// # 参数
///
/// * `output` - 输出字符串
/// * `expected` - 期望包含的字符串
/// * `message` - 断言失败时的消息
pub fn assert_output_contains(output: &str, expected: &str, message: &str) {
    assert!(
        output.contains(expected),
        "{message}\nExpected output to contain: '{expected}'\nActual output: '{output}'"
    );
}

/// 断言输出不包含指定字符串
///
/// # 参数
///
/// * `output` - 输出字符串
/// * `unexpected` - 不应包含的字符串
/// * `message` - 断言失败时的消息
pub fn assert_output_not_contains(output: &str, unexpected: &str, message: &str) {
    assert!(
        !output.contains(unexpected),
        "{message}\nExpected output NOT to contain: '{unexpected}'\nActual output: '{output}'"
    );
}

/// 断言退出码
///
/// # 参数
///
/// * `actual` - 实际退出码
/// * `expected` - 期望退出码
/// * `message` - 断言失败时的消息
pub fn assert_exit_code(actual: i32, expected: i32, message: &str) {
    assert_eq!(
        actual, expected,
        "{message}\nExpected exit code: {expected}\nActual exit code: {actual}"
    );
}

/// 断言两个命令结果相同（用于兼容性测试）
///
/// # 参数
///
/// * `our_result` - 我们的 kill 命令结果
/// * `system_result` - 系统 kill 命令结果
/// * `message` - 断言失败时的消息
pub fn assert_results_compatible(
    our_result: &CommandResult,
    system_result: &CommandResult,
    message: &str,
) {
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "{message}\nExit codes differ:\nOurs: {}\nSystem: {}",
        our_result.exit_code, system_result.exit_code
    );

    // 输出可能有细微差异，但关键内容应该相同
    // 这里只检查退出码，输出格式可以有所不同
}

/// 启动一个测试进程
///
/// # 返回值
///
/// 返回子进程句柄
pub fn spawn_test_process() -> Child {
    Command::new("sleep")
        .arg("300") // 睡眠 5 分钟
        .spawn()
        .expect("Failed to spawn test process")
}

/// 等待进程启动
///
/// # 参数
///
/// * `pid` - 进程 ID
pub fn wait_for_process_start(pid: u32) {
    // 简单等待进程启动，不进行验证以避免潜在的死循环
    std::thread::sleep(Duration::from_millis(100));
    
    // 可选：通过检查 /proc 文件系统来验证进程存在（更安全）
    #[cfg(target_os = "linux")]
    {
        let proc_path = format!("/proc/{}", pid);
        if !std::path::Path::new(&proc_path).exists() {
            panic!("Test process {} should be running", pid);
        }
    }
}

/// 清理测试进程
///
/// # 参数
///
/// * `child` - 子进程句柄
pub fn cleanup_test_process(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// 检查是否有系统 kill 命令可用
///
/// # 返回值
///
/// 如果系统有 kill 命令返回 true，否则返回 false
pub fn has_system_kill() -> bool {
    Command::new("/bin/kill")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_kill_command_basic() {
        let result = run_kill_command(&["--version"]);
        assert!(result.is_success());
        assert!(result.stdout.contains("kill"));
    }

    #[test]
    fn test_command_result_is_success() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        assert!(result.is_success());
        assert!(!result.is_failure());
    }

    #[test]
    fn test_command_result_is_failure() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };
        assert!(!result.is_success());
        assert!(result.is_failure());
    }
}