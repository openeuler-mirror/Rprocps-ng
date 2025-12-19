//! kill -a/--all 选项兼容性测试
//!
//! 测试全局选项的参数解析兼容性
//! -a/--all 选项用于按进程名称查找时不限制 UID
//! 由于实际发送信号需要有效的 PID，这些测试主要验证参数解析的正确性
//! 通过不提供 PID 参数来触发 "not enough arguments" 错误，验证选项被正确解析
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 14.1, 14.2**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -a 选项的参数解析
/// 不提供 PID 参数，验证选项被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.1**
#[test]
fn test_all_short() {
    run_kill_compat_test_with_log(
        "kill_all",
        "test_all_short",
        &["-a"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --all 选项的参数解析
/// 不提供 PID 参数，验证选项被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.2**
#[test]
fn test_all_long() {
    run_kill_compat_test_with_log(
        "kill_all",
        "test_all_long",
        &["--all"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
