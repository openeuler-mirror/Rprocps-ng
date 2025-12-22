//! pgrep --nslist 选项兼容性测试
//!
//! 测试 --nslist 选项的退出码、标准输出和标准错误
//! --nslist 选项指定要检查的命名空间类型列表
//! 有效值：ipc, mnt, net, pid, user, uts
//!
//! 测试场景：
//! - 单个命名空间类型
//! - 多个命名空间类型
//! - 所有命名空间类型
//! - 无效命名空间类型
//! - 与 --ns 选项组合使用
//!
//! **Validates: Requirements 11.2**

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
// 需求 11.2: --nslist 选项测试
// ============================================================================

/// 测试 --nslist 选项（单个命名空间类型 - net）
/// 与 --ns 组合使用
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_net() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_net",
        &["--ns", "1", "--nslist", "net", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - pid）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_pid() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_pid",
        &["--ns", "1", "--nslist", "pid", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - user）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_user() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_user",
        &["--ns", "1", "--nslist", "user", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - mnt）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_mnt() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_mnt",
        &["--ns", "1", "--nslist", "mnt", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - ipc）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_ipc() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_ipc",
        &["--ns", "1", "--nslist", "ipc", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - uts）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_uts() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_uts",
        &["--ns", "1", "--nslist", "uts", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（多个命名空间类型）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_multiple() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_multiple",
        &["--ns", "1", "--nslist", "net,pid", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（所有命名空间类型）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_all() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_all",
        &["--ns", "1", "--nslist", "ipc,mnt,net,pid,user,uts", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项（无效命名空间类型）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_nslist_invalid() {
    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_invalid",
        &["--ns", "1", "--nslist", "invalid", "."],
        STRICT_MODES,
    );
}

/// 测试 --nslist 选项（不带 --ns）
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_without_ns() {
    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_without_ns",
        &["--nslist", "net,pid", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项与 -l 组合
/// 使用退出码和标准错误对比模式（进程列表动态变化）
#[test]
fn test_nslist_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_with_list_name",
        &["--ns", "1", "--nslist", "net", "-l", "."],
        EXIT_STDERR_MODES,
    );
}

/// 测试 --nslist 选项与 -c 组合
/// 使用退出码和标准错误对比模式（进程数量动态变化）
#[test]
fn test_nslist_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_nslist",
        "test_nslist_with_count",
        &["--ns", "1", "--nslist", "pid", "-c", "."],
        EXIT_STDERR_MODES,
    );
}
