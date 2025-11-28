//! 批量操作兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在批量操作方面的兼容性

#[macro_use]
mod common;

use common::*;

compat_test!(test_multiple_pids, || {
    let batch = TestProcessBatch::spawn(2);
    let pid_strings = batch.pid_strings();
    let pids: Vec<&str> = pid_strings.iter().map(|s| s.as_str()).collect();
    
    let mut args = vec!["-0"];
    args.extend(pids);

    let our_result = run_kill_command(&args);
    let system_result = run_system_kill_command(&args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_multiple_pids",
        &args,
        &our_result,
        &system_result,
        "多个 PID 的退出码应该一致"
    );

    assert_success(&our_result, "发送信号到多个进程应该成功");
    assert_success(&system_result, "系统命令发送信号到多个进程应该成功");
});

compat_test!(test_mixed_valid_invalid_pids, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-0", &pid, "999999"];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_mixed_valid_invalid_pids",
        args,
        &our_result,
        &system_result,
        "混合有效/无效 PID 的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_many_pids, || {
    let batch = TestProcessBatch::spawn(5);
    let pid_strings = batch.pid_strings();
    let pids: Vec<&str> = pid_strings.iter().map(|s| s.as_str()).collect();
    
    let mut args = vec!["-0"];
    args.extend(pids);

    let our_result = run_kill_command(&args);
    let system_result = run_system_kill_command(&args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_many_pids",
        &args,
        &our_result,
        &system_result,
        "大量 PID 的退出码应该一致"
    );

    assert_success(&our_result, "发送信号到大量进程应该成功");
});