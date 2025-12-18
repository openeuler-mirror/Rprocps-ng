//! free --pebi 选项兼容性测试
//!
//! 测试 PiB 单位选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 9**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 --pebi 长选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pebi_long() {
    run_free_compat_test_with_log(
        "free_pebi",
        "test_pebi_long",
        &["--pebi"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
