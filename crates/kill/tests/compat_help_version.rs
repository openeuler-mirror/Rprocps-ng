//! 帮助和版本信息兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在帮助和版本信息方面的兼容性

#[macro_use]
mod common;

use common::*;

compat_test!(test_help_exit_code, || {
    let args = &["--help"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_help_exit_code",
        args,
        &our_result,
        &system_result,
        "帮助命令的退出码应该与系统命令一致"
    );
    
    // 验证输出包含帮助信息
    assert_output_contains(
        &our_result.combined_output(),
        "Usage",
        "帮助信息应该包含 Usage"
    );
});

compat_test!(test_version_exit_code, || {
    let args = &["--version"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_version_exit_code",
        args,
        &our_result,
        &system_result,
        "版本命令的退出码应该与系统命令一致"
    );
    
    // 验证输出包含版本信息
    assert!(
        our_result.combined_output().contains("kill")
            || our_result.combined_output().contains("version"),
        "版本信息应该包含 kill 或 version"
    );
});

compat_test!(test_help_output_format, || {
    let result = run_kill_command(&["--help"]);
    
    assert_success(&result, "帮助命令应该成功");
    
    let output = result.combined_output();
    
    // 验证帮助信息包含关键部分
    let expected_sections = vec!["Usage", "Options", "signal"];
    for section in expected_sections {
        assert_output_contains(
            &output,
            section,
            &format!("帮助信息应该包含 {} 部分", section)
        );
    }
    
    // 验证包含关键选项
    assert_output_contains(&output, "-l", "应该包含 -l 选项");
    assert_output_contains(&output, "--help", "应该包含 --help 选项");
    assert_output_contains(&output, "--version", "应该包含 --version 选项");
});

compat_test!(test_short_help_option, || {
    let args = &["-h"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_short_help_option",
        args,
        &our_result,
        &system_result,
        "短帮助选项的退出码应该一致"
    );
});