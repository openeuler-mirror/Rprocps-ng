//! pwdx 选项组合兼容性测试
//!
//! 本测试模块验证 pwdx 工具在各种选项和参数组合场景下与原生 procps-ng pwdx 工具的兼容性。
//! 测试包括帮助选项与 PID 参数组合、重复 PID 参数以及大量 PID 参数的场景。

use compat_test::Comparator;

/// 测试帮助选项与 PID 参数的组合
///
/// 验证当同时提供帮助选项和 PID 参数时，两个实现的行为是否一致
#[test]
fn test_help_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_help_with_pid", &["-h", &pid]);
}

/// 测试重复 PID 参数
///
/// 验证当提供多个相同的 PID 时，两个实现的输出是否一致
#[test]
fn test_duplicate_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_duplicate_pids", &[&pid, &pid, &pid]);
}

/// 测试大量 PID 参数
///
/// 验证当提供大量 PID 参数时，两个实现的输出是否一致
#[test]
fn test_many_pids() {
    let current_pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header(
        "test_many_pids",
        &[
            "1",
            &current_pid,
            "1",
            &current_pid,
            "1",
            &current_pid,
            "1",
            &current_pid,
            "1",
            &current_pid,
        ],
    );
}
