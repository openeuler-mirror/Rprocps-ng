//! pgrep -u/--euid 选项兼容性测试
//!
//! 测试 -u 和 --euid 选项的退出码、标准输出和标准错误
//! -u 选项按有效用户 ID (EUID) 过滤进程
//!
//! **Validates: Requirements 6.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 6.1: -u/--euid 选项测试
// ============================================================================

/// 测试 -u 短选项（按 EUID 过滤）
/// 使用当前用户的 UID
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_short",
        &["-u", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 --euid 长选项（按 EUID 过滤）
/// 使用 root 用户的 UID (0)
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_long",
        &["--euid", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 -u 选项使用用户名（root）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_name",
        &["-u", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -u 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_with_list_name",
        &["-u", "root", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -u 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_with_count",
        &["-u", "root", "-c", "init"],
        STRICT_MODES,
    );
}

/// 测试 -u 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_systemd",
        &["-u", "root", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -u 选项使用多个 UID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_euid_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_euid",
        "test_euid_multiple",
        &["-u", "0,1", "init"],
        STRICT_MODES,
    );
}
