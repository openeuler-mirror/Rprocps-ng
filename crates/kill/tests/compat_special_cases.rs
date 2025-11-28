//! 特殊情况兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在特殊情况下的兼容性

#[macro_use]
mod common;

use common::*;

compat_test!(test_signal_zero_special_meaning, || {
    let mut process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-0", &pid];

    // 信号 0 不会实际发送信号，只检查进程是否存在
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_signal_zero_special_meaning",
        args,
        &our_result,
        &system_result,
        "信号 0 的退出码应该一致"
    );

    // 进程应该仍在运行
    assert!(process.is_running(), "进程应该仍在运行");
    
    assert_success(&our_result, "信号 0 应该成功");
    assert_success(&system_result, "系统命令信号 0 应该成功");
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

compat_test!(test_signal_name_with_sig_prefix, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-SIGTERM", &pid];

    // 测试带 SIG 前缀的信号名
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_signal_name_with_sig_prefix",
        args,
        &our_result,
        &system_result,
        "带 SIG 前缀的信号名退出码应该一致"
    );
});

compat_test!(test_signal_name_without_sig_prefix, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-TERM", &pid];

    // 测试不带 SIG 前缀的信号名
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_signal_name_without_sig_prefix",
        args,
        &our_result,
        &system_result,
        "不带 SIG 前缀的信号名退出码应该一致"
    );
});