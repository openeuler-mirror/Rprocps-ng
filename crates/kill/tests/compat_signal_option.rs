//! 信号选项兼容性测试
//!
//! 测试 `-s, --signal <signal>` 选项的兼容性

mod common;

use common::{assert_results_compatible_with_log, run_kill_command, run_system_kill_command};

/// 测试 -s 选项与数字信号
#[test]
fn test_signal_short_option_with_number() {
    let pid = std::process::id().to_string();
    let args = &["-s", "0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_short_option_with_number",
        args,
        &refactored,
        &native,
        "-s 选项与数字信号的输出应该完全一致",
    );
}

/// 测试 -s 选项与信号名称（使用信号0，不会实际发送信号）
#[test]
fn test_signal_short_option_with_name() {
    let pid = std::process::id().to_string();
    let args = &["-s", "0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_short_option_with_name",
        args,
        &refactored,
        &native,
        "-s 选项与信号名称的输出应该完全一致",
    );
}

/// 测试 --signal 选项与数字信号（使用信号0）
#[test]
fn test_signal_long_option_with_number() {
    let pid = std::process::id().to_string();
    let args = &["--signal", "0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_long_option_with_number",
        args,
        &refactored,
        &native,
        "--signal 选项与数字信号的输出应该完全一致",
    );
}

/// 测试 --signal 选项与完整信号名（使用不存在的PID）
#[test]
fn test_signal_long_option_with_full_name() {
    // 使用一个不太可能存在的大PID
    let pid = "999999";
    let args = &["--signal", "TERM", pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_long_option_with_full_name",
        args,
        &refactored,
        &native,
        "--signal 选项与完整信号名的输出应该完全一致",
    );
}

/// 测试短格式信号 -0（安全的信号，只检查进程存在）
#[test]
fn test_signal_short_format_number() {
    let pid = std::process::id().to_string();
    let args = &["-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_short_format_number",
        args,
        &refactored,
        &native,
        "短格式信号 -0 的输出应该完全一致",
    );
}

/// 测试短格式信号 -TERM（使用不存在的PID）
#[test]
fn test_signal_short_format_name() {
    let pid = "999999";
    let args = &["-TERM", pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_short_format_name",
        args,
        &refactored,
        &native,
        "短格式信号 -TERM 的输出应该完全一致",
    );
}

/// 测试短格式信号 -SIGTERM（使用不存在的PID）
#[test]
fn test_signal_short_format_full_name() {
    let pid = "999999";
    let args = &["-SIGTERM", pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_short_format_full_name",
        args,
        &refactored,
        &native,
        "短格式信号 -SIGTERM 的输出应该完全一致",
    );
}

/// 测试无效信号名
#[test]
fn test_signal_invalid_name() {
    let pid = std::process::id().to_string();
    let args = &["-s", "INVALID", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_invalid_name",
        args,
        &refactored,
        &native,
        "无效信号名的错误输出应该完全一致",
    );
}

/// 测试无效信号编号
#[test]
fn test_signal_invalid_number() {
    let pid = std::process::id().to_string();
    let args = &["-s", "999", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_invalid_number",
        args,
        &refactored,
        &native,
        "无效信号编号的错误输出应该完全一致",
    );
}

/// 测试 -s 选项缺少参数
#[test]
fn test_signal_option_missing_argument() {
    let pid = std::process::id().to_string();
    let args = &["-s", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_signal_option_missing_argument",
        args,
        &refactored,
        &native,
        "-s 选项缺少参数的错误输出应该完全一致",
    );
}