//! pgrep -o/--oldest 选项兼容性测试
//!
//! 测试 -o 和 --oldest 选项的退出码、标准输出和标准错误
//! -o 选项只选择最早启动的进程
//!
//! **Validates: Requirements 5.5**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.5: -o/--oldest 选项测试
// ============================================================================

/// 测试 -o 短选项（选择最早进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_short",
        &["-o", "init"],
        STRICT_MODES,
    );
}

/// 测试 --oldest 长选项（选择最早进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_long",
        &["--oldest", "init"],
        STRICT_MODES,
    );
}

/// 测试 -o 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_systemd",
        &["-o", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -o 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_nonexistent",
        &["-o", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -o 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_with_list_name",
        &["-o", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -o 选项匹配 sh 进程（通常有多个）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_oldest_sh() {
    run_pgrep_compat_test_with_log(
        "pgrep_oldest",
        "test_oldest_sh",
        &["-o", "-A", "sh"],
        STRICT_MODES,
    );
}
