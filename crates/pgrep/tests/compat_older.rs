//! pgrep -O/--older 选项兼容性测试
//!
//! 测试 -O 和 --older 选项的退出码、标准输出和标准错误
//! -O 选项只选择启动时间超过指定秒数的进程
//!
//! **Validates: Requirements 5.6**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.6: -O/--older 选项测试
// ============================================================================

/// 测试 -O 短选项（选择启动超过指定秒数的进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_short",
        &["-O", "1", "init"],
        STRICT_MODES,
    );
}

/// 测试 --older 长选项（选择启动超过指定秒数的进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_long",
        &["--older", "1", "init"],
        STRICT_MODES,
    );
}

/// 测试 -O 选项匹配 systemd 进程（超过 1 秒）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_systemd",
        &["-O", "1", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -O 选项使用较大秒数（超过 60 秒）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_60_seconds() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_60_seconds",
        &["-O", "60", "init"],
        STRICT_MODES,
    );
}

/// 测试 -O 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_nonexistent",
        &["-O", "1", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -O 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_with_list_name",
        &["-O", "1", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -O 选项使用 0 秒（应匹配所有进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_older_zero_seconds() {
    run_pgrep_compat_test_with_log(
        "pgrep_older",
        "test_older_zero_seconds",
        &["-O", "0", "init"],
        STRICT_MODES,
    );
}
