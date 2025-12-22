//! pgrep -t/--terminal 选项兼容性测试
//!
//! 测试 -t 和 --terminal 选项的退出码、标准输出和标准错误
//! -t 选项按控制终端 (TTY) 过滤进程
//!
//! 注意：使用 ? 匹配没有控制终端的进程会返回大量进程，
//! 进程列表在两次执行之间可能会发生变化，
//! 因此对于这类测试使用过滤对比模式。
//!
//! **Validates: Requirements 8.3**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

/// 退出码对比模式（用于动态变化的进程列表测试）
const EXIT_CODE_MODES: &[CompareMode] = &[CompareMode::ExitCode, CompareMode::StderrExact];

// ============================================================================
// 需求 8.3: -t/--terminal 选项测试
// ============================================================================

/// 测试 -t 短选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
/// 仅对比退出码和标准错误（进程列表动态变化）
#[test]
fn test_terminal_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_short",
        &["-t", "?", "."],
        EXIT_CODE_MODES,
    );
}

/// 测试 --terminal 长选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
/// 仅对比退出码和标准错误（进程列表动态变化）
#[test]
fn test_terminal_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_long",
        &["--terminal", "?", "."],
        EXIT_CODE_MODES,
    );
}

/// 测试 -t 选项与 -l 组合（显示进程名）
/// 仅对比退出码和标准错误（进程列表动态变化）
#[test]
fn test_terminal_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_with_list_name",
        &["-t", "?", "-l", "."],
        EXIT_CODE_MODES,
    );
}

/// 测试 -t 选项与 -c 组合（计数）
/// 仅对比退出码和标准错误（进程列表动态变化）
#[test]
fn test_terminal_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_with_count",
        &["-t", "?", "-c", "."],
        EXIT_CODE_MODES,
    );
}

/// 测试 -t 选项使用 pts/0 终端
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_terminal_pts() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_pts",
        &["-t", "pts/0", "."],
        STRICT_MODES,
    );
}

/// 测试 -t 选项使用 tty0 终端
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_terminal_tty() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_tty",
        &["-t", "tty0", "."],
        STRICT_MODES,
    );
}

/// 测试 -t 选项使用多个终端（逗号分隔）
/// 仅对比退出码和标准错误（进程列表动态变化）
#[test]
fn test_terminal_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_terminal",
        "test_terminal_multiple",
        &["-t", "?,pts/0", "."],
        EXIT_CODE_MODES,
    );
}
