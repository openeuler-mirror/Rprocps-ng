//! pgrep -g/--pgroup 选项兼容性测试
//!
//! 测试 -g 和 --pgroup 选项的退出码、标准输出和标准错误
//! -g 选项按进程组 ID (PGID) 过滤进程
//!
//! **Validates: Requirements 7.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 7.1: -g/--pgroup 选项测试
// ============================================================================

/// 测试 -g 短选项（按进程组 ID 过滤）
/// 使用进程组 0（通常是 init 进程组）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_short",
        &["-g", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 --pgroup 长选项（按进程组 ID 过滤）
/// 使用进程组 0
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_long",
        &["--pgroup", "0", "init"],
        STRICT_MODES,
    );
}

/// 测试 -g 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_with_list_name",
        &["-g", "0", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -g 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_with_count",
        &["-g", "0", "-c", "init"],
        STRICT_MODES,
    );
}

/// 测试 -g 选项使用多个进程组 ID（逗号分隔）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_multiple",
        &["-g", "0,1", "init"],
        STRICT_MODES,
    );
}

/// 测试 -g 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pgroup_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_pgroup",
        "test_pgroup_systemd",
        &["-g", "1", "systemd"],
        STRICT_MODES,
    );
}
