//! 详细输出选项兼容性测试
//!
//! 测试 --verbose 选项的兼容性

mod common;

use common::{assert_results_compatible_with_log, run_kill_command, run_system_kill_command};

/// 测试 --verbose 选项
#[test]
fn test_verbose_option() {
    // 注意：这个测试需要一个实际存在的进程
    // 我们使用当前进程的 PID
    let pid = std::process::id().to_string();
    let args = &["--verbose", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_verbose_option",
        args,
        &refactored,
        &native,
        "--verbose 选项的输出应该完全一致",
    );
}

/// 测试 --verbose 选项的输出格式
#[test]
fn test_verbose_output_format() {
    let pid = std::process::id().to_string();
    let args = &["--verbose", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_verbose_output_format",
        args,
        &refactored,
        &native,
        "--verbose 输出格式应该完全一致",
    );
}

/// 测试 --verbose 与多个 PID
#[test]
fn test_verbose_with_multiple_pids() {
    let pid1 = std::process::id().to_string();
    let pid2 = "1"; // init 进程总是存在
    let args = &["--verbose", "-0", &pid1, pid2];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_verbose_with_multiple_pids",
        args,
        &refactored,
        &native,
        "--verbose 与多个 PID 的输出应该完全一致",
    );
}

/// 测试 --verbose 与信号选项组合
#[test]
fn test_verbose_with_signal() {
    let pid = std::process::id().to_string();
    let args = &["--verbose", "-s", "0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_verbose_with_signal",
        args,
        &refactored,
        &native,
        "--verbose 与 -s 选项组合的输出应该完全一致",
    );
}

/// 测试 --verbose 与不存在的 PID
#[test]
fn test_verbose_with_nonexistent_pid() {
    let args = &["--verbose", "-0", "999999"];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_verbose_with_nonexistent_pid",
        args,
        &refactored,
        &native,
        "--verbose 与不存在的 PID 的输出应该完全一致",
    );
}