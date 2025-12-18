//! free --kilo 选项兼容性测试
//!
//! 测试 KB（十进制千字节）单位选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 10**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 --kilo 长选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_kilo_long() {
    run_free_compat_test_with_log(
        "free_kilo",
        "test_kilo_long",
        &["--kilo"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
