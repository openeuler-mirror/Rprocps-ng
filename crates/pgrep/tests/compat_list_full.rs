//! pgrep -a/--list-full 选项兼容性测试
//!
//! 测试 -a 和 --list-full 选项的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 4.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 4.2: -a/--list-full 选项测试
// ============================================================================

/// 测试 -a 短选项（显示完整命令行）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_full",
        "test_list_full_short",
        &["-a", "init"],
        STRICT_MODES,
    );
}

/// 测试 --list-full 长选项（显示完整命令行）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_full",
        "test_list_full_long",
        &["--list-full", "init"],
        STRICT_MODES,
    );
}

/// 测试 -a 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_full",
        "test_list_full_systemd",
        &["-a", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -a 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_list_full",
        "test_list_full_nonexistent",
        &["-a", "xyznoexist"],
        STRICT_MODES,
    );
}
