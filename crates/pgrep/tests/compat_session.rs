//! pgrep -s/--session 选项兼容性测试
//!
//! 测试 -s 和 --session 选项的退出码、标准输出和标准错误
//! -s 选项按会话 ID (SID) 过滤进程
//!
//! **Validates: Requirements 8.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 8.2: -s/--session 选项测试
// ============================================================================

/// 测试 -s 短选项（按会话 ID 过滤）
/// 使用会话 ID 0（匹配当前会话的进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_short",
        &["-s", "0", "."],
        STRICT_MODES,
    );
}

/// 测试 --session 长选项（按会话 ID 过滤）
/// 使用会话 ID 0
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_long",
        &["--session", "0", "."],
        STRICT_MODES,
    );
}

/// 测试 -s 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_with_list_name",
        &["-s", "0", "-l", "."],
        STRICT_MODES,
    );
}

/// 测试 -s 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_with_count",
        &["-s", "0", "-c", "."],
        STRICT_MODES,
    );
}

/// 测试 -s 选项使用会话 ID 1（init/systemd 会话）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_one() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_one",
        &["-s", "1", "."],
        STRICT_MODES,
    );
}

/// 测试 -s 选项使用会话 ID 0（特殊值：匹配当前会话）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_zero() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_zero",
        &["-s", "0", "."],
        STRICT_MODES,
    );
}

/// 测试 -s 选项使用多个会话 ID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_session_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_session",
        "test_session_multiple",
        &["-s", "0,1", "."],
        STRICT_MODES,
    );
}
