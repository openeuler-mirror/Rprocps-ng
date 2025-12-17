//! free -b/--bytes 选项兼容性测试
//!
//! 测试字节单位选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 4**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -b 短选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_bytes_short() {
    run_free_compat_test_with_log(
        "free_bytes",
        "test_bytes_short",
        &["-b"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --bytes 长选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_bytes_long() {
    run_free_compat_test_with_log(
        "free_bytes",
        "test_bytes_long",
        &["--bytes"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
