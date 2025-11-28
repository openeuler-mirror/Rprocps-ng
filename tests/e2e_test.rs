//! 端到端测试
//!
//! 本测试套件通过运行实际的 kill 二进制文件来测试完整的功能。

use std::process::{Command, Output};

/// 命令执行结果
#[derive(Debug)]
#[allow(dead_code)]
struct CommandResult {
    /// 标准输出
    stdout: String,
    /// 标准错误输出
    stderr: String,
    /// 退出码
    exit_code: i32,
}

impl CommandResult {
    /// 从 Output 创建 CommandResult
    fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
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
fn run_kill_command(args: &[&str]) -> CommandResult {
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

/// 断言输出包含指定字符串
///
/// # 参数
///
/// * `output` - 输出字符串
/// * `expected` - 期望包含的字符串
/// * `message` - 断言失败时的消息
fn assert_output_contains(output: &str, expected: &str, message: &str) {
    assert!(
        output.contains(expected),
        "{message}\nExpected output to contain: '{expected}'\nActual output: '{output}'"
    );
}

/// 断言退出码
///
/// # 参数
///
/// * `actual` - 实际退出码
/// * `expected` - 期望退出码
/// * `message` - 断言失败时的消息
fn assert_exit_code(actual: i32, expected: i32, message: &str) {
    assert_eq!(
        actual, expected,
        "{message}\nExpected exit code: {expected}\nActual exit code: {actual}"
    );
}

#[test]
fn test_framework_basic() {
    // 测试框架基础功能 - 运行 --version
    let result = run_kill_command(&["--version"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "Version command should succeed");

    // 验证输出包含版本信息
    assert_output_contains(
        &result.stdout,
        "kill",
        "Version output should contain 'kill'",
    );
}
