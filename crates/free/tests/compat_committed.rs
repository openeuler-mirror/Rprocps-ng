//! free -v/--committed 选项兼容性测试
//!
//! 测试提交内存选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 20**
//!
//! 注意：由于内存数值是动态变化的，使用 StdoutFiltered 模式过滤动态数值进行对比。

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -v 短选项的兼容性
/// 使用过滤对比模式，因为内存数值会动态变化
#[test]
fn test_committed_short() {
    run_free_compat_test_with_log(
        "free_committed",
        "test_committed_short",
        &["-v"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --committed 长选项的兼容性
/// 使用过滤对比模式，因为内存数值会动态变化
#[test]
fn test_committed_long() {
    run_free_compat_test_with_log(
        "free_committed",
        "test_committed_long",
        &["--committed"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
