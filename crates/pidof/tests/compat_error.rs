//! pidof 错误处理兼容性测试
//!
//! 验证错误处理与系统原生 pidof 一致。
//! 使用 compare_stdout 接口（stderr 可能包含路径差异）。
//!
//! _Requirements: 13.1, 13.2, 13.3, 13.4_

use compat_test::Comparator;

/// 测试无效长选项 (--invalid-option)
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_stdout("test_invalid_long_option", &["--invalid-option"]);
}

/// 测试无效短选项 (-z)
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_stdout("test_invalid_short_option", &["-z"]);
}

/// 测试缺少程序名参数
#[test]
fn test_missing_program() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_missing_program", &[]);
}

/// 测试无效的 omit-pid 参数 (-o invalid)
///
/// 原生 pidof 对于无效的 omit-pid 参数只是打印警告但继续执行。
/// 我们的实现已与原生行为保持一致。
#[test]
fn test_invalid_omit_pid() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_invalid_omit_pid", &["-o", "invalid", "bash"]);
}
