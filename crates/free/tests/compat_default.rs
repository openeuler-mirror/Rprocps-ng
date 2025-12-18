//! free 默认输出兼容性测试
//!
//! 测试无参数运行时的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 3.1**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试无参数运行的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_default_output() {
    run_free_compat_test_with_log(
        "free_default",
        "test_default_output",
        &[],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
