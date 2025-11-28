//! 输出格式兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在输出格式方面的兼容性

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

compat_test!(test_help_output_format, || {
    let args = &["--help"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_help_output_format",
        args,
        &our_result,
        &system_result,
        "帮助信息的退出码应该一致"
    );

    // 帮助信息应该输出到 stdout 或 stderr
    assert!(
        !our_result.stdout.is_empty() || !our_result.stderr.is_empty(),
        "帮助信息应该有输出"
    );
    assert!(
        !system_result.stdout.is_empty() || !system_result.stderr.is_empty(),
        "系统帮助信息应该有输出"
    );
});

compat_test!(test_signal_list_output, || {
    let args = &["-l"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_signal_list_output",
        args,
        &our_result,
        &system_result,
        "信号列表的退出码应该一致"
    );

    // 信号列表应该输出到 stdout
    assert!(!our_result.stdout.is_empty(), "信号列表应该输出到 stdout");
    assert!(!system_result.stdout.is_empty(), "系统信号列表应该输出到 stdout");
    
    assert_success(&our_result, "列出信号应该成功");
    assert_success(&system_result, "系统列出信号应该成功");
});