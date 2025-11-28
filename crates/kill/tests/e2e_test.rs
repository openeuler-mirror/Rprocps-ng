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

// ============================================================================
// Task 6.2: 帮助和版本的端到端测试
// ============================================================================

#[test]
fn test_help_long_option() {
    // 测试 --help 选项
    let result = run_kill_command(&["--help"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "--help should succeed");

    // 验证输出包含 "Usage"
    assert_output_contains(&result.stdout, "Usage:", "--help should show usage");

    // 验证输出包含程序名
    assert_output_contains(&result.stdout, "kill", "--help should show program name");

    // 验证输出包含选项说明
    assert_output_contains(&result.stdout, "Options:", "--help should show options");
}

#[test]
fn test_help_short_option() {
    // 测试 -h 选项
    let result = run_kill_command(&["-h"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "-h should succeed");

    // 验证输出包含 "Usage"
    assert_output_contains(&result.stdout, "Usage:", "-h should show usage");

    // 验证输出与 --help 相同（至少包含相同的关键内容）
    let long_result = run_kill_command(&["--help"]);
    assert_eq!(
        result.stdout, long_result.stdout,
        "-h and --help should produce identical output"
    );
}

#[test]
fn test_version_long_option() {
    // 测试 --version 选项
    let result = run_kill_command(&["--version"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "--version should succeed");

    // 验证输出包含版本信息
    assert_output_contains(&result.stdout, "kill", "--version should show program name");

    // 验证输出包含 "procps-ng" 或版本号
    let has_version_info = result.stdout.contains("procps-ng") || result.stdout.contains("0.1");
    assert!(
        has_version_info,
        "--version should show version information"
    );
}

#[test]
fn test_version_short_option() {
    // 测试 -V 选项
    let result = run_kill_command(&["-V"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "-V should succeed");

    // 验证输出包含版本信息
    assert_output_contains(&result.stdout, "kill", "-V should show program name");

    // 验证输出与 --version 相同
    let long_result = run_kill_command(&["--version"]);
    assert_eq!(
        result.stdout, long_result.stdout,
        "-V and --version should produce identical output"
    );
}

// ============================================================================
// Task 6.3: 信号列表的端到端测试 - 基础格式
// ============================================================================

#[test]
fn test_list_signals_oneline_short() {
    // 测试 -l 选项（单行格式）
    let result = run_kill_command(&["-l"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "-l should succeed");

    // 验证输出包含常见信号短名称
    assert_output_contains(&result.stdout, "HUP", "-l should list HUP signal");
    assert_output_contains(&result.stdout, "INT", "-l should list INT signal");
    assert_output_contains(&result.stdout, "TERM", "-l should list TERM signal");
    assert_output_contains(&result.stdout, "KILL", "-l should list KILL signal");

    // 验证输出格式为空格分隔（不包含换行符在信号名之间）
    let lines: Vec<&str> = result.stdout.lines().collect();
    assert!(
        !lines.is_empty(),
        "-l output should contain at least one line"
    );

    // 验证第一行包含多个信号（空格分隔）
    let first_line = lines[0];
    assert!(
        first_line.contains(' '),
        "-l output should be space-separated"
    );
}

#[test]
fn test_list_signals_table_short() {
    // 测试 -L 选项（表格格式）
    let result = run_kill_command(&["-L"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "-L should succeed");

    // 验证输出包含信号编号和完整名称
    assert_output_contains(&result.stdout, "1) SIGHUP", "-L should show signal 1");
    assert_output_contains(&result.stdout, "2) SIGINT", "-L should show signal 2");
    assert_output_contains(&result.stdout, "15) SIGTERM", "-L should show signal 15");
    assert_output_contains(&result.stdout, "9) SIGKILL", "-L should show signal 9");

    // 验证输出为多行（表格格式）
    let lines: Vec<&str> = result.stdout.lines().collect();
    assert!(
        lines.len() > 1,
        "-L output should contain multiple lines (table format)"
    );

    // 验证每行包含多个信号（4列布局）
    for line in lines.iter().take(3) {
        // 检查前几行
        let signal_count = line.matches(')').count();
        assert!(
            signal_count > 0,
            "Each line should contain at least one signal"
        );
    }
}

#[test]
fn test_list_signals_oneline_long() {
    // 测试 --list 选项（单行格式）
    let result = run_kill_command(&["--list"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "--list should succeed");

    // 验证输出与 -l 相同
    let short_result = run_kill_command(&["-l"]);
    assert_eq!(
        result.stdout, short_result.stdout,
        "--list and -l should produce identical output"
    );
}

#[test]
fn test_list_signals_table_long() {
    // 测试 --table 选项（表格格式）
    let result = run_kill_command(&["--table"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "--table should succeed");

    // 验证输出与 -L 相同
    let short_result = run_kill_command(&["-L"]);
    assert_eq!(
        result.stdout, short_result.stdout,
        "--table and -L should produce identical output"
    );
}

// ============================================================================
// Task 1.1: 查询单个信号编号的端到端测试
// ============================================================================

#[test]
fn test_query_signal_by_number_sigterm() {
    // 测试 kill -l 15 (SIGTERM)
    let result = run_kill_command(&["-l", "15"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 TERM
    assert_output_contains(&result.stdout, "TERM", "应该输出 TERM");
}

#[test]
fn test_query_signal_by_number_sigkill() {
    // 测试 kill -l 9 (SIGKILL)
    let result = run_kill_command(&["-l", "9"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 KILL
    assert_output_contains(&result.stdout, "KILL", "应该输出 KILL");
}

#[test]
fn test_query_signal_by_number_sighup() {
    // 测试 kill -l 1 (SIGHUP)
    let result = run_kill_command(&["-l", "1"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 HUP
    assert_output_contains(&result.stdout, "HUP", "应该输出 HUP");
}

#[test]
fn test_query_signal_by_number_sigint() {
    // 测试 kill -l 2 (SIGINT)
    let result = run_kill_command(&["-l", "2"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 INT
    assert_output_contains(&result.stdout, "INT", "应该输出 INT");
}

#[test]
fn test_query_signal_by_number_sigquit() {
    // 测试 kill -l 3 (SIGQUIT)
    let result = run_kill_command(&["-l", "3"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 QUIT
    assert_output_contains(&result.stdout, "QUIT", "应该输出 QUIT");
}

#[test]
fn test_query_signal_by_number_sigusr1() {
    // 测试 kill -l 10 (SIGUSR1)
    let result = run_kill_command(&["-l", "10"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 USR1
    assert_output_contains(&result.stdout, "USR1", "应该输出 USR1");
}

#[test]
fn test_query_signal_by_number_sigusr2() {
    // 测试 kill -l 12 (SIGUSR2)
    let result = run_kill_command(&["-l", "12"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 USR2
    assert_output_contains(&result.stdout, "USR2", "应该输出 USR2");
}

#[test]
fn test_query_signal_by_number_sigchld() {
    // 测试 kill -l 17 (SIGCHLD)
    let result = run_kill_command(&["-l", "17"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 CHLD
    assert_output_contains(&result.stdout, "CHLD", "应该输出 CHLD");
}

#[test]
fn test_query_signal_by_number_sigcont() {
    // 测试 kill -l 18 (SIGCONT)
    let result = run_kill_command(&["-l", "18"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 CONT
    assert_output_contains(&result.stdout, "CONT", "应该输出 CONT");
}

#[test]
fn test_query_signal_by_number_sigstop() {
    // 测试 kill -l 19 (SIGSTOP)
    let result = run_kill_command(&["-l", "19"]);

    // 验证退出码为 0
    assert_exit_code(result.exit_code, 0, "查询信号应该成功");

    // 验证输出包含 STOP
    assert_output_contains(&result.stdout, "STOP", "应该输出 STOP");
}