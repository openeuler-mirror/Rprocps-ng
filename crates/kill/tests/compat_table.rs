//! 信号表格兼容性测试 (-L, --table)
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在信号表格功能方面的兼容性
//! 对应选项: -L, --table

#[macro_use]
mod common;

use common::*;

compat_test!(test_table_short_option, || {
    let args = &["-L"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_table_short_option",
        args,
        &our_result,
        &system_result,
        "-L 选项的输出应该完全一致"
    );
});

compat_test!(test_table_long_option, || {
    let args = &["--table"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_table_long_option",
        args,
        &our_result,
        &system_result,
        "--table 选项的输出应该完全一致"
    );
});