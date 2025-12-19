//! pgrep -l/--list-name 选项兼容性测试
//!
//! 测试 -l 和 --list-name 选项的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 4.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 4.1: -l/--list-name 选项测试
// ============================================================================

/// 测试 -l 短选项（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_name",
        "test_list_name_short",
        &["-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 --list-name 长选项（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_name",
        "test_list_name_long",
        &["--list-name", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_name",
        "test_list_name_systemd",
        &["-l", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -l 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_name",
        "test_list_name_nonexistent",
        &["-l", "xyznoexist"],
        STRICT_MODES,
    );
}
