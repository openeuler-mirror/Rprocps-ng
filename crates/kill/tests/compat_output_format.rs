//! 输出格式兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在输出格式方面的兼容性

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
fn test_success_no_output() {
    skip_if_no_system_kill!();

    let mut child = spawn_test_process();
    let pid = child.id();
    wait_for_process_start(pid);

    let our_result = run_kill_command(&["-0", &pid.to_string()]);
    let system_result = run_system_kill_command(&["-0", &pid.to_string()]).unwrap();

    // 成功时都不应该有输出
    assert!(our_result.stdout.is_empty(), "成功时我们的命令不应该有输出");
    assert!(system_result.stdout.is_empty(), "成功时系统命令不应该有输出");

    cleanup_test_process(child);
}

#[test]
fn test_error_output_to_stderr() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["999999"]);
    let system_result = run_system_kill_command(&["999999"]).unwrap();

    // 错误信息都应该输出到 stderr
    assert!(!our_result.stderr.is_empty(), "我们的错误应该输出到 stderr");
    assert!(!system_result.stderr.is_empty(), "系统错误应该输出到 stderr");

    // stdout 应该为空
    assert!(our_result.stdout.is_empty(), "我们的 stdout 应该为空");
    assert!(system_result.stdout.is_empty(), "系统 stdout 应该为空");
}