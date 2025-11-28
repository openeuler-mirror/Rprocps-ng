//! 信号发送兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在信号发送功能方面的兼容性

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
fn test_send_to_nonexistent_process() {
    skip_if_no_system_kill!();

    let nonexistent_pid = "999999";
    
    let our_result = run_kill_command(&[nonexistent_pid]);
    let system_result = run_system_kill_command(&[nonexistent_pid]).unwrap();

    // 退出码应该一致（都应该失败）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "发送到不存在的进程的退出码应该一致"
    );

    // 都应该失败
    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");
}

#[test]
fn test_send_signal_zero() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    let our_result = run_kill_command(&["-0", &pid.to_string()]);
    let system_result = run_system_kill_command(&["-0", &pid.to_string()]).unwrap();

    // 退出码应该一致（都应该成功）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "发送信号 0 的退出码应该一致"
    );

    cleanup_test_process(child);
}

#[test]
fn test_send_with_signal_option() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    let our_result = run_kill_command(&["-s", "0", &pid.to_string()]);
    let system_result = run_system_kill_command(&["-s", "0", &pid.to_string()]).unwrap();

    // 退出码应该一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "-s 选项的退出码应该一致"
    );

    cleanup_test_process(child);
}