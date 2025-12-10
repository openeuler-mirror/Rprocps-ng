//! sysctl 输出格式兼容性测试
//!
//! 测试输出格式功能与系统原生 sysctl 命令的兼容性。
//!
//! 测试内容包括：
//! - 标准输出格式（name = value）
//! - -b/--binary 二进制输出（不添加换行符）
//! - 多值参数输出（如包含制表符的参数）
//! - 特殊字符处理（空格、换行等）
//!
//! 相关需求：
//! - 需求 6: 输出格式控制

#[macro_use]
mod common;

use common::{run_sysctl_command, run_system_sysctl_command};

#[allow(unused_imports)]
use common::{
    assert_exit_code_compatible_with_log, assert_failure, assert_output_contains,
    assert_results_compatible_stdout_only_with_log, assert_results_compatible_with_log,
    log_test_comparison,
};

// ============================================================================
// 模块结构验证
// ============================================================================

// 占位测试 - 验证模块结构正确
basic_test!(test_compat_output_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================
// 14.2 标准输出格式测试
// 需求: 6.1
//
// 测试默认输出格式 "name = value"
// ============================================================================

// 测试标准输出格式 - 单个参数
// 验证输出格式为 "name = value"
compat_test!(test_standard_output_format_single_param, {
    let args = &["kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_single_param",
        args,
        &our_result,
        &system_result,
    );

    // 额外验证输出格式包含 " = "
    assert_output_contains(
        &our_result.stdout,
        " = ",
        "标准输出格式应包含 ' = ' 分隔符",
    );
});

// 测试标准输出格式 - kernel.ostype 参数
// 验证输出格式为 "name = value"
compat_test!(test_standard_output_format_ostype, {
    let args = &["kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_ostype",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "kernel.ostype = ",
        "输出应以 'kernel.ostype = ' 开头",
    );
});

// 测试标准输出格式 - 多个参数
// 验证每行输出格式为 "name = value"
compat_test!(test_standard_output_format_multiple_params, {
    let args = &["kernel.hostname", "kernel.ostype", "kernel.osrelease"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_multiple_params",
        args,
        &our_result,
        &system_result,
    );

    // 验证每行都包含 " = " 分隔符
    for line in our_result.stdout.lines() {
        assert!(
            line.contains(" = "),
            "每行输出应包含 ' = ' 分隔符，实际: '{}'",
            line
        );
    }
});

// 测试标准输出格式 - 深层嵌套参数
// 验证输出格式为 "name = value"
compat_test!(test_standard_output_format_nested_param, {
    let args = &["net.ipv4.ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_nested_param",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "net.ipv4.ip_forward = ",
        "输出应以 'net.ipv4.ip_forward = ' 开头",
    );
});

// 测试标准输出格式 - vm.swappiness 参数
// 验证输出格式为 "name = value"
compat_test!(test_standard_output_format_vm_swappiness, {
    let args = &["vm.swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_vm_swappiness",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "vm.swappiness = ",
        "输出应以 'vm.swappiness = ' 开头",
    );
});

// 测试标准输出格式 - fs.file-max 参数
// 验证输出格式为 "name = value"
compat_test!(test_standard_output_format_fs_file_max, {
    let args = &["fs.file-max"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_fs_file_max",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "fs.file-max = ",
        "输出应以 'fs.file-max = ' 开头",
    );
});

// 测试标准输出格式 - 使用斜杠分隔的参数名
// 验证输出格式为 "name = value"（参数名应转换为点号分隔）
compat_test!(test_standard_output_format_slash_param, {
    let args = &["kernel/hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_slash_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试标准输出格式 - 混合点号和斜杠分隔的参数名
// 验证输出格式一致性
compat_test!(test_standard_output_format_mixed_separators, {
    let args = &["kernel.hostname", "kernel/ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_standard_output_format_mixed_separators",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 14.3 -b/--binary 二进制输出测试
// 需求: 6.4
//
// 测试 -b/--binary 选项输出值时不添加换行符
// ============================================================================

// 测试 -b 短选项 - 单个参数
// 验证输出仅包含值，不添加换行符
compat_test!(test_binary_output_short_option_single_param, {
    let args = &["-b", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_short_option_single_param",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出不包含参数名和等号
    assert!(
        !our_result.stdout.contains(" = "),
        "Binary 模式输出不应包含 ' = '，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试 --binary 长选项 - 单个参数
// 验证输出仅包含值，不添加换行符
compat_test!(test_binary_output_long_option_single_param, {
    let args = &["--binary", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_long_option_single_param",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾"
    );
});

// 测试 -b 选项 - kernel.ostype 参数
// 验证输出仅包含值（如 "Linux"），不添加换行符
compat_test!(test_binary_output_ostype, {
    let args = &["-b", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_ostype",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾"
    );

    // 验证输出不包含参数名
    assert!(
        !our_result.stdout.contains("kernel.ostype"),
        "Binary 模式输出不应包含参数名"
    );
});

// 测试 -b 选项 - 数值参数
// 验证数值参数的二进制输出
compat_test!(test_binary_output_numeric_value, {
    let args = &["-b", "net.ipv4.ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_numeric_value",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾"
    );

    // 验证输出是数值（0 或 1）
    let value = our_result.stdout.trim();
    assert!(
        value == "0" || value == "1",
        "ip_forward 的值应该是 0 或 1，实际: {:?}",
        value
    );
});

// 测试 -b 选项 - 深层嵌套参数
// 验证深层嵌套参数的二进制输出
compat_test!(test_binary_output_nested_param, {
    let args = &["-b", "vm.swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_nested_param",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾"
    );
});

// 测试 -b 选项 - 多个参数
// 验证多个参数的二进制输出（值之间无分隔符）
compat_test!(test_binary_output_multiple_params, {
    let args = &["-b", "kernel.hostname", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_multiple_params",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.contains('\n'),
        "Binary 模式多参数输出不应包含换行符"
    );

    // 验证输出不包含参数名
    assert!(
        !our_result.stdout.contains("kernel."),
        "Binary 模式输出不应包含参数名"
    );
});

// 测试 -b 选项 - 使用斜杠分隔的参数名
// 验证斜杠分隔参数名的二进制输出
compat_test!(test_binary_output_slash_param, {
    let args = &["-b", "kernel/hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_binary_output_slash_param",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含换行符
    assert!(
        !our_result.stdout.ends_with('\n'),
        "Binary 模式输出不应以换行符结尾"
    );
});

// 测试 -b 选项与标准输出的对比
// 验证 -b 选项确实移除了参数名和换行符
basic_test!(test_binary_vs_standard_output, {
    // 获取标准输出
    let standard_result = run_sysctl_command(&["kernel.hostname"]);
    // 获取二进制输出
    let binary_result = run_sysctl_command(&["-b", "kernel.hostname"]);

    // 标准输出应该包含 " = " 和换行符
    assert!(
        standard_result.stdout.contains(" = "),
        "标准输出应包含 ' = '"
    );
    assert!(
        standard_result.stdout.ends_with('\n'),
        "标准输出应以换行符结尾"
    );

    // 二进制输出不应包含 " = " 和换行符
    assert!(
        !binary_result.stdout.contains(" = "),
        "Binary 输出不应包含 ' = '"
    );
    assert!(
        !binary_result.stdout.ends_with('\n'),
        "Binary 输出不应以换行符结尾"
    );

    // 二进制输出应该是标准输出中 " = " 后面的值（去掉换行符）
    if let Some(value_start) = standard_result.stdout.find(" = ") {
        let expected_value = standard_result.stdout[value_start + 3..].trim_end_matches('\n');
        assert_eq!(
            binary_result.stdout, expected_value,
            "Binary 输出应该等于标准输出中的值部分"
        );
    }
});

// ============================================================================
// 14.4 多值参数输出测试
// 需求: 6.1
//
// 测试包含制表符等多值参数的输出格式
// ============================================================================

// TODO: 实现多值参数输出测试

// ============================================================================
// 14.5 特殊字符处理测试
// 需求: 6.1
//
// 测试包含空格、换行等特殊字符的参数输出
// ============================================================================

// TODO: 实现特殊字符处理测试
