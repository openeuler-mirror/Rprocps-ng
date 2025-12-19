//! kill --timeout 选项兼容性测试
//!
//! 测试超时选项的参数解析兼容性
//! 由于实际发送信号需要有效的 PID，这些测试主要验证参数解析的正确性
//! 通过不提供 PID 参数来触发 "not enough arguments" 错误，验证超时参数被正确解析
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 10.1, 10.2**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 --timeout 5000 KILL 选项的参数解析
/// 不提供 PID 参数，验证超时参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 10.1**
#[test]
fn test_timeout_option() {
    run_kill_compat_test_with_log(
        "kill_timeout",
        "test_timeout_option",
        &["--timeout", "5000", "KILL"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --timeout 参数不足的错误处理
/// 不提供任何参数，验证错误处理的兼容性
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 10.2**
#[test]
fn test_timeout_missing_arguments() {
    run_kill_compat_test_with_log(
        "kill_timeout",
        "test_timeout_missing_arguments",
        &["--timeout"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
