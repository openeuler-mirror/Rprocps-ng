//! 特殊情况兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在特殊情况下的兼容性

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
fn test_signal_zero_special_meaning() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    // 信号 0 不会实际发送信号，只检查进程是否存在
    let our_result = run_kill_command(&["-0", &pid.to_string()]);
    let system_result = run_system_kill_command(&["-0", &pid.to_string()]).unwrap();

    // 退出码应该一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "信号 0 的退出码应该一致"
    );

    // 进程应该仍在运行
    assert!(child.try_wait().unwrap().is_none(), "进程应该仍在运行");

    cleanup_test_process(child);
}

#[test]
fn test_double_dash_separator() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    let our_result = run_kill_command(&["--", &pid.to_string()]);
    let system_result = run_system_kill_command(&["--", &pid.to_string()]).unwrap();

    // 退出码应该一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "-- 分隔符的退出码应该一致"
    );

    cleanup_test_process(child);
}