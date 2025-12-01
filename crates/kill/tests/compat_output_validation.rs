//! 输出验证兼容性测试
//!
//! 测试输出行为的正确性

#[macro_use]
mod common;

use common::*;

compat_test!(test_success_no_output, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-0", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_success_no_output",
        args,
        &our_result,
        &system_result,
        "成功时的退出码应该一致"
    );

    // 成功时都不应该有输出
    assert!(our_result.stdout.is_empty(), "成功时我们的命令不应该有输出");
    assert!(system_result.stdout.is_empty(), "成功时系统命令不应该有输出");
    
    assert_success(&our_result, "命令应该成功");
    assert_success(&system_result, "系统命令应该成功");
});

compat_test!(test_error_output_to_stderr, || {
    let args = &["999999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_error_output_to_stderr",
        args,
        &our_result,
        &system_result,
        "错误时的退出码应该一致"
    );

    // 错误信息都应该输出到 stderr
    assert!(!our_result.stderr.is_empty(), "我们的错误应该输出到 stderr");
    assert!(!system_result.stderr.is_empty(), "系统错误应该输出到 stderr");

    // stdout 应该为空
    assert!(our_result.stdout.is_empty(), "我们的 stdout 应该为空");
    assert!(system_result.stdout.is_empty(), "系统 stdout 应该为空");
    
    assert_failure(&our_result, "命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});
