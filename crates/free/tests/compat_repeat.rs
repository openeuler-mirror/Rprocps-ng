//! free 重复输出选项兼容性测试
//!
//! 测试 -c/--count 和 -s/--seconds 选项的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 22.1, 22.2**
//!
//! 注意：对于 -s -c 组合测试，由于两个命令不是同时执行的，内存数值会有变化，
//! 因此使用 StdoutFiltered 模式过滤动态数值进行对比。

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -c 1 选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_one() {
    run_free_compat_test_with_log(
        "free_repeat",
        "test_count_one",
        &["-c", "1"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --count 1 选项的完整兼容性
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_long_one() {
    run_free_compat_test_with_log(
        "free_repeat",
        "test_count_long_one",
        &["--count", "1"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s 1 -c 2 组合选项的兼容性
/// 使用过滤对比模式，因为多次输出时内存数值会动态变化
#[test]
fn test_seconds_count_combo() {
    run_free_compat_test_with_log(
        "free_repeat",
        "test_seconds_count_combo",
        &["-s", "1", "-c", "2"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --seconds 1 --count 2 组合选项的兼容性
/// 使用过滤对比模式，因为多次输出时内存数值会动态变化
#[test]
fn test_seconds_count_long_combo() {
    run_free_compat_test_with_log(
        "free_repeat",
        "test_seconds_count_long_combo",
        &["--seconds", "1", "--count", "2"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
