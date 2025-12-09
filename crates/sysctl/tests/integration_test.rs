//! sysctl 集成测试
//!
//! 注意：根据实现计划，集成测试不在本次实现范围内。
//! 此文件仅作为目录占位符。

mod common;

#[test]
fn test_placeholder() {
    // 占位测试
    assert!(true);
}

#[test]
fn test_run_sysctl_command_help() {
    // 测试 run_sysctl_command 函数能正常执行 --help
    let result = common::run_sysctl_command(&["--help"]);
    assert!(result.is_success(), "sysctl --help should succeed");
    assert!(
        result.stdout.contains("Usage") || result.stdout.contains("usage"),
        "Help output should contain usage information"
    );
}

#[test]
fn test_run_sysctl_command_version() {
    // 测试 run_sysctl_command 函数能正常执行 --version
    let result = common::run_sysctl_command(&["--version"]);
    assert!(result.is_success(), "sysctl --version should succeed");
    assert!(
        result.stdout.contains("sysctl"),
        "Version output should contain 'sysctl'"
    );
}

// 使用 compat_test! 宏的兼容性测试示例
compat_test!(test_compat_help_exit_code, {
    // 测试 --help 选项的退出码与系统命令一致
    let our_result = common::run_sysctl_command(&["--help"]);
    let system_result = common::run_system_sysctl_command(&["--help"]).unwrap();

    // 只比较退出码（帮助信息格式可能不同）
    common::assert_exit_code_compatible_with_log(
        "test_compat_help_exit_code",
        &["--help"],
        &our_result,
        &system_result,
    );
});

// 使用 basic_test! 宏的基础测试示例
basic_test!(test_basic_help_contains_usage, {
    let result = common::run_sysctl_command(&["--help"]);
    assert!(result.is_success());
    common::assert_output_contains(
        &result.stdout,
        "Usage",
        "Help output should contain 'Usage'",
    );
});
