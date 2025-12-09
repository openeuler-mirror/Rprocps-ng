//! sysctl 帮助信息兼容性测试
//!
//! 测试 --help 和 -h 选项的输出与系统原生 sysctl 命令的兼容性。
//!
//! 注意：版本信息（--version/-V）不在兼容性测试范围内，
//! 因为版本号和格式可能与上游不同。
//!
//! _需求: 1.1, 1.2_

#[macro_use]
mod common;

use common::{
    assert_exit_code_compatible_with_log, assert_results_compatible_with_log, run_sysctl_command,
    run_system_sysctl_command,
};

// 测试 --help 退出码与系统命令一致
// _需求: 1.1_
compat_test!(test_help_exit_code, {
    let args = &["--help"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log("test_help_exit_code", args, &our_result, &system_result);
});

// 测试 --help 输出格式与系统命令一致
// 验证包含 Usage 部分、Options 部分和关键选项说明
// _需求: 1.1_
compat_test!(test_help_output_format, {
    let args = &["--help"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证输出与系统命令完全一致（包含 Usage、Options 和所有选项说明）
    assert_results_compatible_with_log(
        "test_help_output_format",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -h 短选项
// 验证 -h 与 --help 输出一致，且与系统命令一致
// _需求: 1.1_
compat_test!(test_short_help_option, {
    let args = &["-h"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证 -h 输出与系统命令完全一致
    assert_results_compatible_with_log(
        "test_short_help_option",
        args,
        &our_result,
        &system_result,
    );
});
