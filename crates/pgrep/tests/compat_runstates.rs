//! pgrep -r/--runstates 选项兼容性测试
//!
//! 测试 -r 和 --runstates 选项的退出码、标准输出和标准错误
//! -r 选项按进程运行状态过滤进程
//!
//! 进程状态说明：
//! - S: 可中断睡眠 (Sleeping)
//! - R: 运行中 (Running)
//! - D: 不可中断睡眠 (Disk sleep)
//! - Z: 僵尸进程 (Zombie)
//! - T: 停止 (Stopped)
//! - I: 空闲 (Idle)
//!
//! 注意：进程状态是高度动态变化的，在两次执行之间可能会发生变化，
//! 因此只对比退出码，不对比标准输出内容。
//!
//! **Validates: Requirements 9.1**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 仅退出码对比模式（用于高度动态的进程状态测试）
/// 进程状态在两次执行之间可能会变化，只对比退出码
const EXIT_CODE_ONLY: &[CompareMode] = &[CompareMode::ExitCode];

// ============================================================================
// 需求 9.1: -r/--runstates 选项测试
// ============================================================================

/// 测试 -r 短选项（按运行状态 S 过滤）
/// S 状态表示可中断睡眠，是最常见的进程状态
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_s() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_s",
        &["-r", "S", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 --runstates 长选项（按运行状态 S 过滤）
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_s_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_s_long",
        &["--runstates", "S", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项（按运行状态 R 过滤）
/// R 状态表示正在运行或可运行
///
/// 注意：此测试被忽略，因为 R 状态的进程非常短暂，
/// 在两次执行之间结果高度不稳定（退出码可能不同）
#[test]
#[ignore = "R 状态进程非常短暂，测试结果不稳定"]
fn test_runstates_r() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_r",
        &["-r", "R", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项（按运行状态 D 过滤）
/// D 状态表示不可中断睡眠（通常是等待 I/O）
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_d() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_d",
        &["-r", "D", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项（按运行状态 Z 过滤）
/// Z 状态表示僵尸进程
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_z() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_z",
        &["-r", "Z", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项（按运行状态 T 过滤）
/// T 状态表示停止（被信号停止或正在被跟踪）
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_t() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_t",
        &["-r", "T", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项（按运行状态 I 过滤）
/// I 状态表示空闲内核线程
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_i() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_i",
        &["-r", "I", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项使用多个状态
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_multiple() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_multiple",
        &["-r", "SR", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项与 -l 组合（显示进程名）
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_with_list_name",
        &["-r", "S", "-l", "."],
        EXIT_CODE_ONLY,
    );
}

/// 测试 -r 选项与 -c 组合（计数）
/// 仅对比退出码（进程状态高度动态变化）
#[test]
fn test_runstates_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_runstates",
        "test_runstates_with_count",
        &["-r", "S", "-c", "."],
        EXIT_CODE_ONLY,
    );
}
