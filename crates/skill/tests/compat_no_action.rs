//! 模拟模式兼容性测试
//!
//! 本测试模块验证 skill 工具的模拟模式功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-n` 和 `--no-action` 选项，以及模拟模式与其他选项的组合。
//!
//! 模拟模式允许用户预览操作结果而不实际发送信号，这对于验证命令参数非常有用。

use compat_test::Comparator;

/// 测试 `-n` 短选项模拟模式
#[test]
fn test_no_action_short() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_short", &["-n", "-p", &pid]);
}

/// 测试 `--no-action` 长选项模拟模式
#[test]
fn test_no_action_long() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_long", &["--no-action", "-p", &pid]);
}

/// 测试模拟模式与用户选择组合
#[test]
fn test_no_action_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_user", &["-n", "-u", &current_user]);
}

/// 测试模拟模式与终端选择组合
#[test]
fn test_no_action_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_tty", &["-n", "-t", "pts/0"]);
}

/// 测试模拟模式与命令选择组合
#[test]
fn test_no_action_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_command", &["-n", "-c", "bash"]);
}

/// 测试模拟模式与 PID 选择组合
#[test]
fn test_no_action_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_pid", &["-n", "-p", &pid]);
}

/// 测试模拟模式与信号编号组合
#[test]
fn test_no_action_with_signal_number() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_signal_number",
        &["-n", "-s", "15", "-p", &pid],
    );
}

/// 测试模拟模式与信号名称组合
#[test]
fn test_no_action_with_signal_name() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_signal_name",
        &["-n", "-s", "TERM", "-p", &pid],
    );
}

/// 测试模拟模式与传统信号格式组合
#[test]
fn test_no_action_with_traditional_signal() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_traditional_signal",
        &["-n", "-9", "-p", &pid],
    );
}

/// 测试模拟模式与详细输出组合
#[test]
fn test_no_action_with_verbose() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_verbose", &["-n", "-v", "-p", &pid]);
}

/// 测试模拟模式与多个选择条件组合
#[test]
fn test_no_action_with_multiple_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_multiple_criteria",
        &["-n", "-p", &pid, "-u", &current_user],
    );
}

/// 测试模拟模式与位置参数 PID 组合
#[test]
fn test_no_action_with_positional_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_action_with_positional_pid", &["-n", &pid]);
}

/// 测试模拟模式与多个 PID 组合
#[test]
fn test_no_action_with_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_multiple_pids",
        &["-n", "-p", &pid, "-p", "1"],
    );
}

/// 测试模拟模式与不存在的 PID
#[test]
fn test_no_action_with_nonexistent_pid() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_nonexistent_pid",
        &["-n", "-p", "999999"],
    );
}

/// 测试模拟模式与不存在的用户
#[test]
fn test_no_action_with_nonexistent_user() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_nonexistent_user",
        &["-n", "-u", "nonexistentuser123"],
    );
}

/// 测试模拟模式与位置参数用户名组合
#[test]
fn test_no_action_with_positional_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_positional_user",
        &["-n", &current_user],
    );
}

/// 测试模拟模式与信号和详细输出组合
#[test]
fn test_no_action_with_signal_and_verbose() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_signal_and_verbose",
        &["-n", "-v", "-s", "KILL", "-p", &pid],
    );
}

/// 测试模拟模式与所有选择条件组合
#[test]
fn test_no_action_with_all_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_with_all_criteria",
        &[
            "-n",
            "-p",
            &pid,
            "-u",
            &current_user,
            "-c",
            "bash",
            "-t",
            "pts/0",
        ],
    );
}
