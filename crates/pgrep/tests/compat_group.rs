//! pgrep -G/--group 选项兼容性测试
//!
//! 测试 -G 和 --group 选项的退出码、标准输出和标准错误
//! -G 选项按真实组 ID (GID) 过滤进程
//!
//! **Validates: Requirements 7.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 7.2: -G/--group 选项测试
// ============================================================================

/// 测试 -G 短选项（按 GID 过滤）
/// 使用 root 组的 GID (0)
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_short",
        &["-G", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 --group 长选项（按 GID 过滤）
/// 使用 root 组的 GID (0)
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_long",
        &["--group", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 -G 选项使用组名（root）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_name",
        &["-G", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -G 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_with_list_name",
        &["-G", "root", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -G 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_with_count",
        &["-G", "root", "-c", "init"],
        STRICT_MODES,
    );
}

/// 测试 -G 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_systemd",
        &["-G", "root", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -G 选项使用多个 GID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_group_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_group",
        "test_group_multiple",
        &["-G", "0,1", "init"],
        STRICT_MODES,
    );
}
