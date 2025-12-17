//! free --help 选项兼容性测试
//!
//! 测试帮助信息的退出码、标准输出和标准错误

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 --help 选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_help_long() {
    run_free_compat_test_with_log(
        "free_help",
        "test_help_long",
        &["--help"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
