//! pgrep --signal 选项兼容性测试
//!
//! 测试 --signal 选项的退出码、标准输出和标准错误
//! --signal 选项指定要发送的信号（供 pkill 使用）
//!
//! 测试场景：
//! - 使用信号名称（如 TERM、HUP、KILL）
//! - 使用信号编号（如 15、1、9）
//! - 无效信号名称
//! - 无效信号编号
//! - 与其他选项组合使用
//!
//! **Validates: Requirements 12.1, 12.2**

use compat_test::tools::pgrep::{has_system_pgrep, run_pgrep_compat_test_with_log};
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 12.1: --signal 选项测试（信号名称）
// ============================================================================

/// 测试 --signal 选项（信号名称 TERM）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_term() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_term",
        &["--signal", "TERM", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号名称 HUP）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_hup() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_hup",
        &["--signal", "HUP", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号名称 KILL）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_kill() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_kill",
        &["--signal", "KILL", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号名称 INT）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_int() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_int",
        &["--signal", "INT", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号名称 USR1）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_usr1() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_usr1",
        &["--signal", "USR1", "bash"],
        STRICT_MODES,
    );
}

// ============================================================================
// 需求 12.2: --signal 选项测试（信号编号）
// ============================================================================

/// 测试 --signal 选项（信号编号 15 = TERM）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_15() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_15",
        &["--signal", "15", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号编号 1 = HUP）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_1() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_1",
        &["--signal", "1", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号编号 9 = KILL）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_9() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_9",
        &["--signal", "9", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（信号编号 2 = INT）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_2() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_2",
        &["--signal", "2", "bash"],
        STRICT_MODES,
    );
}

// ============================================================================
// 无效信号测试
// ============================================================================

/// 测试 --signal 选项（无效信号名称）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_invalid_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_invalid_name",
        &["--signal", "INVALID_SIGNAL", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（无效信号编号 - 过大）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_invalid_number_large() {
    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_invalid_number_large",
        &["--signal", "999", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项（无效信号编号 - 负数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_invalid_number_negative() {
    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_invalid_number_negative",
        &["--signal", "-1", "bash"],
        STRICT_MODES,
    );
}

// ============================================================================
// 组合选项测试
// ============================================================================

/// 测试 --signal 选项与 -l 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_with_list_name",
        &["--signal", "TERM", "-l", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项与 -c 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_with_count",
        &["--signal", "TERM", "-c", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项与 -u 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_with_euid() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let uid = unsafe { libc::getuid() }.to_string();
    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_with_euid",
        &["--signal", "TERM", "-u", &uid, "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项与 -n 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_with_newest() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_with_newest",
        &["--signal", "TERM", "-n", "bash"],
        STRICT_MODES,
    );
}

/// 测试 --signal 选项与 -o 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_signal_with_oldest() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_signal",
        "test_signal_with_oldest",
        &["--signal", "TERM", "-o", "bash"],
        STRICT_MODES,
    );
}
