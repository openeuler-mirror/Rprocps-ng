//! pgrep -n/--newest 选项兼容性测试
//!
//! 测试 -n 和 --newest 选项的退出码、标准输出和标准错误
//! -n 选项只选择最新启动的进程
//!
//! **Validates: Requirements 5.4**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.4: -n/--newest 选项测试
// ============================================================================

/// 测试 -n 短选项（选择最新进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_short",
        &["-n", "init"],
        STRICT_MODES,
    );
}

/// 测试 --newest 长选项（选择最新进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_long",
        &["--newest", "init"],
        STRICT_MODES,
    );
}

/// 测试 -n 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_systemd",
        &["-n", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -n 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_nonexistent",
        &["-n", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -n 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_with_list_name",
        &["-n", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -n 选项匹配 sh 进程（通常有多个）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_newest_sh() {
    run_pgrep_compat_test_with_log(
        "pgrep_newest",
        "test_newest_sh",
        &["-n", "-A", "sh"],
        STRICT_MODES,
    );
}
