//! pgrep -f/--full 选项兼容性测试
//!
//! 测试 -f 和 --full 选项的退出码、标准输出和标准错误
//! -f 选项使用完整命令行进行匹配，而不仅仅是进程名
//!
//! **Validates: Requirements 5.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.1: -f/--full 选项测试
// ============================================================================

/// 测试 -f 短选项（使用完整命令行匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_full",
        "test_full_short",
        &["-f", "init"],
        STRICT_MODES,
    );
}

/// 测试 --full 长选项（使用完整命令行匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_full",
        "test_full_long",
        &["--full", "init"],
        STRICT_MODES,
    );
}

/// 测试 -f 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_full",
        "test_full_systemd",
        &["-f", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -f 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_full",
        "test_full_nonexistent",
        &["-f", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -f 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_full",
        "test_full_with_list_name",
        &["-f", "-l", "init"],
        STRICT_MODES,
    );
}
