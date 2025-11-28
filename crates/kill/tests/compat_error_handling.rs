//! 错误处理兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在错误处理方面的兼容性

mod common;

use common::*;

/// 检查是否应该运行兼容性测试
fn should_run_compatibility_tests() -> bool {
    has_system_kill()
}

/// 跳过测试的宏（如果没有系统 kill 命令）
macro_rules! skip_if_no_system_kill {
    () => {
        if !should_run_compatibility_tests() {
            eprintln!("跳过兼容性测试：系统没有 /bin/kill 命令");
            return;
        }
    };
}

#[test]
fn test_invalid_signal_name() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["-INVALID", "999999"]);
    let system_result = run_system_kill_command(&["-INVALID", "999999"]).unwrap();

    // 退出码应该一致（都应该失败）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "无效信号名的退出码应该一致"
    );

    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");
}

#[test]
fn test_invalid_pid() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["abc"]);
    let system_result = run_system_kill_command(&["abc"]).unwrap();

    // 退出码应该一致（都应该失败）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "无效 PID 的退出码应该一致"
    );

    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");
}

#[test]
fn test_no_arguments() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&[]);
    let system_result = run_system_kill_command(&[]).unwrap();

    // 退出码应该一致（都应该失败）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "无参数的退出码应该一致"
    );

    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");
}

#[test]
fn test_invalid_signal_number() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["-l", "999"]);
    let system_result = run_system_kill_command(&["-l", "999"]).unwrap();

    // 退出码应该一致（都应该失败）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "无效信号编号的退出码应该一致"
    );

    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");
}