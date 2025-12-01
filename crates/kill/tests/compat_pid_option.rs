//! -p, --pid 选项兼容性测试
//!
//! 测试 -p/--pid 选项的兼容性，该选项用于仅打印 PID 而不发送信号

mod common;

use common::{assert_results_compatible_with_log, run_kill_command, run_system_kill_command};

/// 测试 -p 短选项
#[test]
fn test_pid_short_option() {
    let pid = std::process::id().to_string();
    let args = &["-p", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_short_option",
        args,
        &refactored,
        &native,
        "-p 选项应该仅打印 PID",
    );
}

/// 测试 --pid 长选项
#[test]
fn test_pid_long_option() {
    let pid = std::process::id().to_string();
    let args = &["--pid", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_long_option",
        args,
        &refactored,
        &native,
        "--pid 选项应该仅打印 PID",
    );
}

/// 测试 -p 选项与单个 PID
#[test]
fn test_pid_option_single_pid() {
    let pid = std::process::id().to_string();
    let args = &["-p", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_option_single_pid",
        args,
        &refactored,
        &native,
        "-p 选项与单个 PID 的输出应该完全一致",
    );
}

/// 测试 -p 选项与多个 PID
#[test]
fn test_pid_option_multiple_pids() {
    let pid1 = std::process::id().to_string();
    let pid2 = "1"; // init 进程
    let args = &["-p", &pid1, pid2];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_option_multiple_pids",
        args,
        &refactored,
        &native,
        "-p 选项与多个 PID 的输出应该完全一致",
    );
}


/// 测试 -p 选项的退出码
#[test]
fn test_pid_option_exit_code() {
    let pid = std::process::id().to_string();
    let args = &["-p", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_option_exit_code",
        args,
        &refactored,
        &native,
        "-p 选项应该返回退出码 0",
    );
}

/// 测试 -p 选项不发送信号
#[test]
fn test_pid_option_no_signal_sent() {
    // 这个测试验证 -p 选项不会实际发送信号
    // 我们使用当前进程，如果发送了信号，进程可能会被影响
    let pid = std::process::id().to_string();
    let args = &["-p", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_option_no_signal_sent",
        args,
        &refactored,
        &native,
        "-p 选项不应该发送信号",
    );
}


/// 测试 -p 选项输出格式（每行一个 PID）
#[test]
fn test_pid_option_output_format() {
    let pid1 = std::process::id().to_string();
    let pid2 = "1";
    let pid3 = "2";
    let args = &["-p", &pid1, pid2, pid3];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_pid_option_output_format",
        args,
        &refactored,
        &native,
        "-p 选项应该每行输出一个 PID",
    );
}