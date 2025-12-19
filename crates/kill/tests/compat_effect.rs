//! kill 信号发送效果兼容性测试
//!
//! 测试信号发送的实际效果与系统 kill 一致
//! 包括进程终止、信号接收、进程组信号、信号 0 检测和权限错误测试
//!
//! **Property 6: 信号发送效果一致性**
//! **Property 7: 进程终止效果**
//! **Property 8: 信号 0 检测一致性**
//! **Validates: Requirements 15.1-15.10**

use compat_test::tools::kill::{
    has_system_kill, run_kill_effect_test, run_kill_permission_error_test,
    run_kill_process_group_effect_test, run_kill_signal_zero_test, run_kill_terminate_test,
    TestProcess,
};

// ============================================================================
// 19.1 进程终止测试 (Requirements 15.1, 15.2, 15.3)
// ============================================================================

/// 测试 SIGTERM 终止进程
/// 验证 SIGTERM 信号能正确终止进程，且退出码与系统 kill 一致
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Feature: kill-compat-test, Property 7: 进程终止效果**
/// **Validates: Requirements 15.1**
#[test]
fn test_sigterm_terminates_process() {
    run_kill_terminate_test("kill_effect", "test_sigterm_terminates_process", "TERM");
}

/// 测试 SIGKILL 强制终止进程
/// 验证 SIGKILL 信号能强制终止进程，且退出码与系统 kill 一致
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Feature: kill-compat-test, Property 7: 进程终止效果**
/// **Validates: Requirements 15.2**
#[test]
fn test_sigkill_terminates_process() {
    run_kill_terminate_test("kill_effect", "test_sigkill_terminates_process", "KILL");
}

/// 测试退出码与系统 kill 一致
/// 对比我们的 kill 和系统 kill 发送 SIGTERM 后的退出码
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.3**
#[test]
fn test_exit_code_consistency() {
    run_kill_effect_test("kill_effect", "test_exit_code_consistency", "TERM");
}

// ============================================================================
// 19.2 信号接收测试 (Requirements 15.4, 15.5)
// ============================================================================

/// 测试 SIGUSR1 信号发送效果
/// 验证 SIGUSR1 信号发送的退出码与系统 kill 一致
/// 注意：sleep 进程默认会被 SIGUSR1 终止
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.4**
#[test]
fn test_sigusr1_effect() {
    run_kill_effect_test("kill_effect", "test_sigusr1_effect", "USR1");
}

/// 测试 SIGUSR2 信号发送效果
/// 验证 SIGUSR2 信号发送的退出码与系统 kill 一致
/// 注意：sleep 进程默认会被 SIGUSR2 终止
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.5**
#[test]
fn test_sigusr2_effect() {
    run_kill_effect_test("kill_effect", "test_sigusr2_effect", "USR2");
}

// ============================================================================
// 19.3 进程组信号效果测试 (Requirements 15.6, 15.7)
// ============================================================================

/// 测试负数 PID 发送信号到进程组
/// 验证使用负数 PID 发送信号的效果与系统 kill 一致
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.6**
#[test]
fn test_negative_pid_process_group() {
    run_kill_process_group_effect_test("kill_effect", "test_negative_pid_process_group", "TERM");
}

/// 测试 PID=0 发送信号到当前进程组
/// 注意：此测试可能影响当前进程组中的其他进程，需要谨慎
/// 使用信号 0 来测试，避免实际终止进程
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.7**
#[test]
fn test_pid_zero_current_process_group() {
    // 使用信号 0 测试 PID=0，避免终止当前进程组中的进程
    // 这样可以安全地验证参数解析和权限检查的一致性
    if !has_system_kill() {
        eprintln!("跳过测试: 系统没有 kill 命令");
        return;
    }

    // 使用 run_kill_signal_zero_test 测试 PID=0
    // PID=0 表示当前进程组，应该成功（有权限）
    run_kill_signal_zero_test(
        "kill_effect",
        "test_pid_zero_current_process_group",
        0,
        true,
    );
}

// ============================================================================
// 19.4 信号 0 检测测试 (Requirements 15.8, 15.9)
// ============================================================================

/// 测试向存在的进程发送信号 0
/// 验证信号 0 检测存在进程时返回成功（退出码 0）
///
/// **Feature: kill-compat-test, Property 8: 信号 0 检测一致性**
/// **Validates: Requirements 15.8**
#[test]
fn test_signal_zero_existing_process() {
    if !has_system_kill() {
        eprintln!("跳过测试: 系统没有 kill 命令");
        return;
    }

    // 创建一个测试进程
    let process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");
    let pid = process.pid();

    // 测试信号 0 检测存在的进程
    run_kill_signal_zero_test(
        "kill_effect",
        "test_signal_zero_existing_process",
        pid,
        true,
    );

    // process 会在 drop 时被清理
}

/// 测试向不存在的进程发送信号 0
/// 验证信号 0 检测不存在进程时返回失败（退出码非 0）
///
/// **Feature: kill-compat-test, Property 8: 信号 0 检测一致性**
/// **Validates: Requirements 15.9**
#[test]
fn test_signal_zero_nonexistent_process() {
    if !has_system_kill() {
        eprintln!("跳过测试: 系统没有 kill 命令");
        return;
    }

    // 使用一个很大的 PID，几乎肯定不存在
    // 注意：Linux 的最大 PID 通常是 32768 或 4194304（取决于配置）
    // 使用 999999999 作为不存在的 PID
    let nonexistent_pid = 999_999_999;

    run_kill_signal_zero_test(
        "kill_effect",
        "test_signal_zero_nonexistent_process",
        nonexistent_pid,
        false,
    );
}

// ============================================================================
// 19.5 权限错误测试 (Requirements 15.10)
// ============================================================================

/// 测试向无权限的进程发送信号
/// 验证向 PID 1 (init/systemd) 发送信号时的错误处理与系统 kill 一致
/// 普通用户没有权限向 PID 1 发送信号
///
/// **Feature: kill-compat-test, Property 6: 信号发送效果一致性**
/// **Validates: Requirements 15.10**
#[test]
fn test_permission_error() {
    // 跳过 root 用户的测试，因为 root 有权限向任何进程发送信号
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("跳过测试: root 用户有权限向任何进程发送信号");
        return;
    }

    // 向 PID 1 (init/systemd) 发送信号，普通用户应该没有权限
    run_kill_permission_error_test("kill_effect", "test_permission_error", 1, "TERM");
}

/// 测试向无权限的进程发送信号 0
/// 验证使用信号 0 检测无权限进程时的错误处理与系统 kill 一致
///
/// **Feature: kill-compat-test, Property 8: 信号 0 检测一致性**
/// **Validates: Requirements 15.10**
#[test]
fn test_permission_error_signal_zero() {
    // 跳过 root 用户的测试
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("跳过测试: root 用户有权限向任何进程发送信号");
        return;
    }

    // 向 PID 1 发送信号 0，普通用户应该没有权限
    run_kill_permission_error_test("kill_effect", "test_permission_error_signal_zero", 1, "0");
}
