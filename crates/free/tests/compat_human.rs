//! free -h/--human 选项兼容性测试
//!
//! 测试人类可读格式选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 15**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -h 短选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_human_short() {
    run_free_compat_test_with_log(
        "free_human",
        "test_human_short",
        &["-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --human 长选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_human_long() {
    run_free_compat_test_with_log(
        "free_human",
        "test_human_long",
        &["--human"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
