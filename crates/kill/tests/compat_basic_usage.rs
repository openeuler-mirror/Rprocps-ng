//! 基本用法兼容性测试
//!
//! 测试 kill 命令的基本功能

#[macro_use]
mod common;

use common::*;

compat_test!(test_send_to_nonexistent_process, || {
    let nonexistent_pid = "999999";
    let args = &[nonexistent_pid];
    
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_send_to_nonexistent_process",
        args,
        &our_result,
        &system_result,
        "发送到不存在的进程的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_send_signal_zero, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-0", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_send_signal_zero",
        args,
        &our_result,
        &system_result,
        "发送信号 0 的退出码应该一致"
    );

    assert_success(&our_result, "我们的命令应该成功");
    assert_success(&system_result, "系统命令应该成功");
});

compat_test!(test_send_with_signal_option, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-s", "0", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_send_with_signal_option",
        args,
        &our_result,
        &system_result,
        "-s 选项的退出码应该一致"
    );

    assert_success(&our_result, "使用 -s 选项应该成功");
    assert_success(&system_result, "系统命令使用 -s 选项应该成功");
});

compat_test!(test_double_dash_separator, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["--", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_double_dash_separator",
        args,
        &our_result,
        &system_result,
        "-- 分隔符的退出码应该一致"
    );
});

compat_test!(test_negative_pid, || {
    // 负数 PID 有特殊含义（进程组）
    let args = &["-0", "-1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_negative_pid",
        args,
        &our_result,
        &system_result,
        "负数 PID 的退出码应该一致"
    );
});
