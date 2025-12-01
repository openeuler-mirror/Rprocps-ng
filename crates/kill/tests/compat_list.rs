//! 信号列表兼容性测试 (-l, --list)
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在信号列表功能方面的兼容性
//! 对应选项: -l, --list[=<signal>]

#[macro_use]
mod common;

use common::*;

compat_test!(test_list_all_signals, || {
    let args = &["-l"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_list_all_signals",
        args,
        &our_result,
        &system_result,
        "-l 选项的输出应该完全一致"
    );
});

compat_test!(test_list_long_option, || {
    let args = &["--list"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_list_long_option",
        args,
        &our_result,
        &system_result,
        "--list 选项的输出应该完全一致"
    );
});

compat_test!(test_query_signal_by_number, || {
    let test_signals = vec!["1", "2", "9", "15"];

    for signal_num in test_signals {
        let args = &["-l", signal_num];
        let our_result = run_kill_command(args);
        let system_result = run_system_kill_command(args)
            .expect("System kill command should be available");

        assert_results_compatible_with_log(
            &format!("test_query_signal_by_number_{}", signal_num),
            args,
            &our_result,
            &system_result,
            &format!("查询信号 {} 的输出应该完全一致", signal_num)
        );
    }
});

compat_test!(test_query_signal_by_name, || {
    let test_signals = vec!["TERM", "KILL", "HUP", "INT"];

    for signal_name in test_signals {
        let args = &["-l", signal_name];
        let our_result = run_kill_command(args);
        let system_result = run_system_kill_command(args)
            .expect("System kill command should be available");

        assert_results_compatible_with_log(
            &format!("test_query_signal_by_name_{}", signal_name),
            args,
            &our_result,
            &system_result,
            &format!("查询信号 {} 的输出应该完全一致", signal_name)
        );
    }
});

compat_test!(test_query_signal_by_full_name, || {
    let test_signals = vec!["SIGTERM", "SIGKILL", "SIGHUP", "SIGINT"];

    for signal_name in test_signals {
        let args = &["-l", signal_name];
        let our_result = run_kill_command(args);
        let system_result = run_system_kill_command(args)
            .expect("System kill command should be available");

        assert_results_compatible_with_log(
            &format!("test_query_signal_by_full_name_{}", signal_name),
            args,
            &our_result,
            &system_result,
            &format!("查询信号 {} 的输出应该完全一致", signal_name)
        );
    }
});

compat_test!(test_query_invalid_signal_number, || {
    let args = &["-l", "999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_query_invalid_signal_number",
        args,
        &our_result,
        &system_result,
        "查询无效信号编号的输出应该完全一致"
    );
});

compat_test!(test_query_invalid_signal_name, || {
    let args = &["-l", "INVALID"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_query_invalid_signal_name",
        args,
        &our_result,
        &system_result,
        "查询无效信号名称的输出应该完全一致"
    );
});