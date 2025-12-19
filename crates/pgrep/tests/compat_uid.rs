//! pgrep -U/--uid 选项兼容性测试
//!
//! 测试 -U 和 --uid 选项的退出码、标准输出和标准错误
//! -U 选项按真实用户 ID (UID) 过滤进程
//!
//! **Validates: Requirements 6.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 6.2: -U/--uid 选项测试
// ============================================================================

/// 测试 -U 短选项（按 UID 过滤）
/// 使用 root 用户的 UID (0)
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_short",
        &["-U", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 --uid 长选项（按 UID 过滤）
/// 使用 root 用户的 UID (0)
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_long",
        &["--uid", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 -U 选项使用用户名（root）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_name",
        &["-U", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -U 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_with_list_name",
        &["-U", "root", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -U 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_with_count",
        &["-U", "root", "-c", "init"],
        STRICT_MODES,
    );
}

/// 测试 -U 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_systemd",
        &["-U", "root", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -U 选项使用多个 UID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_uid_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_uid",
        "test_uid_multiple",
        &["-U", "0,1", "init"],
        STRICT_MODES,
    );
}
