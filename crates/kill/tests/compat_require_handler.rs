//! kill -r/--require-handler 选项兼容性测试
//!
//! 测试信号处理器检查选项的参数解析兼容性
//! -r/--require-handler 选项用于检查目标进程是否有信号处理器，只有存在时才发送信号
//! 由于实际发送信号需要有效的 PID，这些测试主要验证参数解析的正确性
//! 通过不提供 PID 参数来触发 "not enough arguments" 错误，验证选项被正确解析
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 13.1, 13.2**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -r 选项的参数解析
/// 不提供 PID 参数，验证选项被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 13.1**
#[test]
fn test_require_handler_short() {
    run_kill_compat_test_with_log(
        "kill_require_handler",
        "test_require_handler_short",
        &["-r"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --require-handler 选项的参数解析
/// 不提供 PID 参数，验证选项被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 13.2**
#[test]
fn test_require_handler_long() {
    run_kill_compat_test_with_log(
        "kill_require_handler",
        "test_require_handler_long",
        &["--require-handler"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
