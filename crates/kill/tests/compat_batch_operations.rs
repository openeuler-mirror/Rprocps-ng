//! 批量操作兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在批量操作方面的兼容性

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
fn test_multiple_pids() {
    skip_if_no_system_kill!();

    let mut child1 = spawn_test_process();
    let mut child2 = spawn_test_process();
    let pid1 = child1.id();
    let pid2 = child2.id();
    
    wait_for_process_start(pid1);
    wait_for_process_start(pid2);

    let our_result = run_kill_command(&["-0", &pid1.to_string(), &pid2.to_string()]);
    let system_result = run_system_kill_command(&["-0", &pid1.to_string(), &pid2.to_string()]).unwrap();

    // 退出码应该一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "多个 PID 的退出码应该一致"
    );

    cleanup_test_process(child1);
    cleanup_test_process(child2);
}

#[test]
fn test_mixed_valid_invalid_pids() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    let our_result = run_kill_command(&["-0", &pid.to_string(), "999999"]);
    let system_result = run_system_kill_command(&["-0", &pid.to_string(), "999999"]).unwrap();

    // 退出码应该一致（都应该失败，因为有一个 PID 不存在）
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "混合有效/无效 PID 的退出码应该一致"
    );

    assert!(our_result.is_failure(), "我们的命令应该失败");
    assert!(system_result.is_failure(), "系统命令应该失败");

    cleanup_test_process(child);
}