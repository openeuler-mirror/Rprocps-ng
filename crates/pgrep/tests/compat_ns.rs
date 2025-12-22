//! pgrep --ns 选项兼容性测试
//!
//! 测试 --ns 选项的退出码、标准输出和标准错误
//! --ns 选项匹配与指定 PID 属于同一命名空间的进程
//!
//! 测试场景：
//! - 使用 PID 1 作为命名空间参考
//! - 使用当前进程 PID 作为命名空间参考
//! - 与其他选项组合使用
//!
//! **Validates: Requirements 11.1**

use compat_test::tools::pgrep::{has_system_pgrep, run_pgrep_compat_test_with_log};
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

/// 退出码和标准错误对比模式（用于动态进程列表的测试）
const EXIT_STDERR_MODES: &[CompareMode] = &[CompareMode::ExitCode, CompareMode::StderrExact];

// ============================================================================
// 需求 11.1: --ns 选项测试
// ============================================================================

/// 测试 --ns 选项（使用 PID 1）
/// 匹配与 PID 1 属于同一命名空间的进程
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_ns() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns",
        &["--ns", "1", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --ns 选项（使用当前进程 PID）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ns_self() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pid = std::process::id().to_string();
    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_self",
        &["--ns", &pid, "."],
        STRICT_MODES,
    );
}

/// 测试 --ns 选项（不存在的 PID）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_ns_nonexistent_pid() {
    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_nonexistent_pid",
        &["--ns", "999999999", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --ns 选项与 -l 组合
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_ns_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_with_list_name",
        &["--ns", "1", "-l", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --ns 选项与 -c 组合
/// 使用退出码和标准错误对比模式（进程数量动态变化）
#[test]
fn test_ns_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_with_count",
        &["--ns", "1", "-c", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --ns 选项与 -u 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ns_with_euid() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_with_euid",
        &["--ns", "1", "-u", "root", "."],
        STRICT_MODES,
    );
}

/// 测试 --ns 选项与特定进程名模式
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ns_with_pattern() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_ns",
        "test_ns_with_pattern",
        &["--ns", "1", "init|systemd"],
        STRICT_MODES,
    );
}
