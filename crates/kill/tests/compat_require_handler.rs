//! `-r, --require-handler` 选项兼容性测试
//!
//! 测试 `-r` 和 `--require-handler` 选项的行为，确保与原生 kill 命令一致。
//!
//! 该选项用于要求目标进程必须有信号处理器才发送信号。

mod common;

use common::{assert_results_compatible_with_log, run_kill_command, run_system_kill_command};

#[test]
fn test_require_handler_short_option_with_init() {
    // 测试 -r 选项（短选项）
    // init 进程 (PID 1) 通常没有 SIGTERM 的处理器
    let args = &["-r", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_short_option_with_init",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项对 init 进程的行为"
    );
}

#[test]
fn test_require_handler_long_option_with_init() {
    // 测试 --require-handler 选项（长选项）
    let args = &["--require-handler", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_long_option_with_init",
        args,
        &our_result,
        &system_result,
        "测试 --require-handler 选项对 init 进程的行为"
    );
}

#[test]
fn test_require_handler_with_signal_zero() {
    // 测试 -r 选项与信号 0 组合
    // 信号 0 用于检查进程是否存在
    let args = &["-r", "-0", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_signal_zero",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项与信号 0 的组合"
    );
}

#[test]
fn test_require_handler_with_nonexistent_pid() {
    // 测试 -r 选项对不存在的进程
    let args = &["-r", "999999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_nonexistent_pid",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项对不存在的进程的行为"
    );
}

#[test]
fn test_require_handler_with_signal_option() {
    // 测试 -r 选项与 -s 选项组合
    let args = &["-r", "-s", "TERM", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_signal_option",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项与 -s 选项的组合"
    );
}

#[test]
fn test_require_handler_with_verbose() {
    // 测试 -r 选项与 --verbose 选项组合
    let args = &["-r", "--verbose", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_verbose",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项与 --verbose 选项的组合"
    );
}

#[test]
fn test_require_handler_exit_code_no_handler() {
    // 测试 -r 选项的退出码（当进程没有处理器时）
    // init 进程通常没有 SIGTERM 处理器
    let args = &["-r", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_exit_code_no_handler",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项的退出码（无处理器情况）"
    );
}

#[test]
fn test_require_handler_with_nonexistent_pid_exit_code() {
    // 测试 -r 选项对不存在进程的退出码
    let args = &["-r", "999999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_nonexistent_pid_exit_code",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项对不存在进程的退出码"
    );
}

#[test]
fn test_require_handler_with_multiple_pids() {
    // 测试 -r 选项与多个 PID
    let args = &["-r", "1", "2"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_with_multiple_pids",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项与多个 PID"
    );
}

#[test]
fn test_require_handler_combined_with_signal() {
    // 测试 -r 选项与信号选项的组合（-r -9）
    let args = &["-r", "-9", "1"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_require_handler_combined_with_signal",
        args,
        &our_result,
        &system_result,
        "测试 -r 选项与信号选项的组合"
    );
}