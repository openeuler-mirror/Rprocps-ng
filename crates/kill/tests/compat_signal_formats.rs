//! 信号格式兼容性测试
//!
//! 测试各种信号表示格式

#[macro_use]
mod common;

use common::*;

compat_test!(test_send_with_signal_name, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-SIGTERM", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_send_with_signal_name",
        args,
        &our_result,
        &system_result,
        "使用信号名称的退出码应该一致"
    );
});

compat_test!(test_send_with_signal_number, || {
    let process = TestProcess::spawn();
    let pid = process.pid().to_string();
    let args = &["-15", &pid];

    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_send_with_signal_number",
        args,
        &our_result,
        &system_result,
        "使用信号编号的退出码应该一致"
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
