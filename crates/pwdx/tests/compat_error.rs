//! pwdx 错误处理兼容性测试
//!
//! 本测试模块验证 pwdx 工具在各种错误场景下的行为与原生 procps-ng pwdx 工具的兼容性。
//! 测试包括不存在的 PID、无效 PID 格式、缺少参数以及混合有效和无效 PID 的场景。

use compat_test::Comparator;

/// 测试不存在的 PID 的错误处理
///
/// 使用一个不太可能存在的 PID (999999) 进行测试，验证错误消息与原生实现一致
#[test]
fn test_nonexistent_pid() {
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_nonexistent_pid", &["999999"]);
}

/// 测试无效 PID 格式的错误处理
///
/// 使用非数字字符串作为 PID 参数，验证错误处理与原生实现一致
#[test]
fn test_invalid_pid_format() {
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_invalid_pid_format", &["abc"]);
}

/// 测试无参数情况的错误处理
///
/// 不提供任何参数运行 pwdx，验证错误提示与原生实现一致
#[test]
fn test_no_arguments() {
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_no_arguments", &[]);
}

/// 测试混合有效和无效 PID 的处理
///
/// 同时提供有效的 PID 和不存在的 PID，验证输出与原生实现一致
#[test]
fn test_mixed_valid_invalid_pids() {
    let current_pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_mixed_valid_invalid_pids", &[&current_pid, "999999"]);
}
