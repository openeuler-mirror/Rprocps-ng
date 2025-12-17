//! 断言辅助函数
//!
//! 提供兼容性测试所需的断言函数

use compat_test::{CommandResult, CompareMode, Comparator};

/// CommandResult 的扩展 trait
pub trait CommandResultExt {
    /// 检查命令是否成功
    fn is_success(&self) -> bool;
    /// 检查命令是否失败
    fn is_failure(&self) -> bool;
    /// 获取合并的输出（stdout + stderr）
    fn combined_output(&self) -> String;
}

impl CommandResultExt for CommandResult {
    fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    fn is_failure(&self) -> bool {
        self.exit_code != 0
    }

    fn combined_output(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

/// 断言输出包含指定字符串
#[track_caller]
pub fn assert_output_contains(output: &str, expected: &str, message: &str) {
    assert!(
        output.contains(expected),
        "{message}\nExpected output to contain: '{expected}'\nActual output: '{output}'"
    );
}

/// 断言输出不包含指定字符串
#[track_caller]
#[allow(dead_code)]
pub fn assert_output_not_contains(output: &str, unexpected: &str, message: &str) {
    assert!(
        !output.contains(unexpected),
        "{message}\nExpected output NOT to contain: '{unexpected}'\nActual output: '{output}'"
    );
}

/// 断言退出码
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code(actual: i32, expected: i32, message: &str) {
    assert_eq!(
        actual, expected,
        "{message}\nExpected exit code: {expected}\nActual exit code: {actual}"
    );
}

/// 断言命令成功
#[track_caller]
pub fn assert_success(result: &CommandResult, message: &str) {
    assert!(
        result.is_success(),
        "{}\nCommand failed with exit code: {}\nStderr: {}",
        message,
        result.exit_code,
        result.stderr
    );
}

/// 断言命令失败
#[track_caller]
pub fn assert_failure(result: &CommandResult, message: &str) {
    assert!(
        result.is_failure(),
        "{}\nCommand succeeded unexpectedly\nStdout: {}",
        message,
        result.stdout
    );
}

/// 断言两个命令结果兼容（使用 compat-test 的 Comparator）
///
/// 要求退出码、标准输出、标准错误都完全一致
#[track_caller]
pub fn assert_results_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    message: &str,
) {
    let comparator = Comparator::exact();
    let result = comparator.compare(
        our_result,
        system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );

    assert!(
        result.is_success(),
        "{}\n{}",
        message,
        result.error_message(test_name, args)
    );
}

/// 记录测试命令和结果（兼容旧 API）
///
/// 此函数保留用于向后兼容，实际上使用 compat-test 的对比功能
#[allow(dead_code)]
pub fn log_test_comparison(
    _test_name: &str,
    _args: &[&str],
    _our_result: &CommandResult,
    _system_result: &CommandResult,
) {
    // 使用 compat-test 的日志功能时，日志记录由 Comparator 处理
    // 此函数保留用于向后兼容，但不再执行实际的日志记录
    // 如果需要详细日志，可以使用 TestLogger
}
