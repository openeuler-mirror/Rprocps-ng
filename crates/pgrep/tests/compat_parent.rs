//! pgrep -P/--parent 选项兼容性测试
//!
//! 测试 -P 和 --parent 选项的退出码、标准输出和标准错误
//! -P 选项按父进程 ID (PPID) 过滤进程
//!
//! **Validates: Requirements 8.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 8.1: -P/--parent 选项测试
// ============================================================================

/// 测试 -P 短选项（按父进程 ID 过滤）
/// 使用 PPID 1（init/systemd 的子进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_short",
        &["-P", "1", "."],
        STRICT_MODES,
    );
}

/// 测试 --parent 长选项（按父进程 ID 过滤）
/// 使用 PPID 1
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_long",
        &["--parent", "1", "."],
        STRICT_MODES,
    );
}

/// 测试 -P 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_with_list_name",
        &["-P", "1", "-l", "."],
        STRICT_MODES,
    );
}

/// 测试 -P 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_with_count",
        &["-P", "1", "-c", "."],
        STRICT_MODES,
    );
}

/// 测试 -P 选项使用多个父进程 ID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_multiple",
        &["-P", "1,2", "."],
        STRICT_MODES,
    );
}

/// 测试 -P 选项使用 PPID 0（内核线程的父进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_parent_zero() {
    run_pgrep_compat_test_with_log(
        "pgrep_parent",
        "test_parent_zero",
        &["-P", "0", "."],
        STRICT_MODES,
    );
}
