//! pgrep -c/--count 选项兼容性测试
//!
//! 测试 -c 和 --count 选项的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 4.3**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 4.3: -c/--count 选项测试
// ============================================================================

/// 测试 -c 短选项（显示匹配进程数量）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_count",
        "test_count_short",
        &["-c", "init"],
        STRICT_MODES,
    );
}

/// 测试 --count 长选项（显示匹配进程数量）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_count",
        "test_count_long",
        &["--count", "init"],
        STRICT_MODES,
    );
}

/// 测试 -c 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_count",
        "test_count_systemd",
        &["-c", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -c 选项匹配不存在的进程（应返回 0）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_count",
        "test_count_nonexistent",
        &["-c", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -c 选项匹配正则表达式
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_regex() {
    run_pgrep_compat_test_with_log(
        "pgrep_count",
        "test_count_regex",
        &["-c", "^s"],
        STRICT_MODES,
    );
}
