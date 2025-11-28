//! 错误处理兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在错误处理方面的兼容性

#[macro_use]
mod common;

use common::*;

compat_test!(test_invalid_signal_name, || {
    let args = &["-INVALID", "999999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_invalid_signal_name",
        args,
        &our_result,
        &system_result,
        "无效信号名的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_invalid_pid, || {
    let args = &["abc"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_invalid_pid",
        args,
        &our_result,
        &system_result,
        "无效 PID 的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_no_arguments, || {
    let args: &[&str] = &[];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_no_arguments",
        args,
        &our_result,
        &system_result,
        "无参数的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_invalid_signal_number, || {
    let args = &["-l", "999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_invalid_signal_number",
        args,
        &our_result,
        &system_result,
        "无效信号编号的退出码应该一致"
    );

    assert_failure(&our_result, "我们的命令应该失败");
    assert_failure(&system_result, "系统命令应该失败");
});

compat_test!(test_permission_denied, || {
    // 尝试向 PID 1 (init/systemd) 发送信号，通常会因权限不足而失败
    let args = &["1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    // 两者都应该失败（除非以 root 运行）
    if our_result.is_failure() && system_result.is_failure() {
        assert_results_compatible_with_log(
            "test_permission_denied",
            args,
            &our_result,
            &system_result,
            "权限不足时的退出码应该一致"
        );
    }
});