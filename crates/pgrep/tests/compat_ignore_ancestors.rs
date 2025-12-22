//! pgrep -A/--ignore-ancestors 选项兼容性测试
//!
//! 测试 -A 和 --ignore-ancestors 选项的退出码、标准输出和标准错误
//! -A 选项排除 pgrep 自身及其祖先进程（父进程、祖父进程等）
//!
//! 注意：进程列表是动态变化的，在两次执行之间可能会发生变化，
//! 因此对于匹配大量进程的测试使用过滤对比模式。
//!
//! **Validates: Requirements 9.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式（用于稳定的测试）
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

/// 过滤对比模式（用于动态变化的进程列表测试）
const FILTERED_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutFiltered,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 9.2: -A/--ignore-ancestors 选项测试
// ============================================================================

/// 测试 -A 短选项（排除祖先进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_short",
        &["-A", "."],
        STRICT_MODES,
    );
}

/// 测试 --ignore-ancestors 长选项（排除祖先进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_long",
        &["--ignore-ancestors", "."],
        STRICT_MODES,
    );
}

/// 测试 -A 选项与 -l 组合（显示进程名）
/// 使用过滤对比模式（kworker 线程名称动态变化）
#[test]
fn test_ignore_ancestors_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_list_name",
        &["-A", "-l", "."],
        FILTERED_MODES,
    );
}

/// 测试 -A 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_count",
        &["-A", "-c", "."],
        STRICT_MODES,
    );
}

/// 测试 -A 选项与 -f 组合（完整命令行匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_with_full() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_full",
        &["-A", "-f", "."],
        STRICT_MODES,
    );
}

/// 测试 -A 选项与 -a 组合（显示完整命令行）
/// 使用过滤对比模式（kworker 线程名称动态变化）
#[test]
fn test_ignore_ancestors_with_list_full() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_list_full",
        &["-A", "-a", "."],
        FILTERED_MODES,
    );
}

/// 测试 -A 选项匹配特定进程名
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_with_pattern() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_pattern",
        &["-A", "bash"],
        STRICT_MODES,
    );
}

/// 测试 -A 选项与 -u 组合（按用户过滤）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_ancestors_with_euid() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_ancestors",
        "test_ignore_ancestors_with_euid",
        &["-A", "-u", "root", "."],
        STRICT_MODES,
    );
}
