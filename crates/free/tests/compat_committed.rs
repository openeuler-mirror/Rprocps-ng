//! free -v/--committed 选项兼容性测试
//!
//! 测试提交内存选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 20**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -v 短选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_committed_short() {
    run_free_compat_test_with_log(
        "free_committed",
        "test_committed_short",
        &["-v"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --committed 长选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_committed_long() {
    run_free_compat_test_with_log(
        "free_committed",
        "test_committed_long",
        &["--committed"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
