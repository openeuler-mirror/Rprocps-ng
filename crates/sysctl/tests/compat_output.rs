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

// 测试多值参数输出 - fs.file-nr（包含制表符分隔的3个值）
// 验证输出格式与系统命令一致
compat_test!(test_multivalue_output_file_nr, {
    let args = &["fs.file-nr"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_multivalue_output_file_nr",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "fs.file-nr = ",
        "输出应以 'fs.file-nr = ' 开头",
    );

    // 验证输出包含制表符（多值参数特征）
    assert!(
        our_result.stdout.contains('\t'),
        "fs.file-nr 输出应包含制表符分隔的多个值，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试多值参数输出 - fs.inode-nr（包含制表符分隔的2个值）
// 注意：fs.inode-nr 的值是动态变化的，因此只验证输出格式，不比较具体值
basic_test!(test_multivalue_output_inode_nr, {
    let args = &["fs.inode-nr"];
    let our_result = run_sysctl_command(args);

    // 验证命令执行成功
    assert!(
        our_result.exit_code == 0,
        "命令应执行成功，退出码: {}",
        our_result.exit_code
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "fs.inode-nr = ",
        "输出应以 'fs.inode-nr = ' 开头",
    );

    // 验证输出包含制表符（多值参数特征）
    assert!(
        our_result.stdout.contains('\t'),
        "fs.inode-nr 输出应包含制表符分隔的多个值，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出格式：应该有2个制表符��隔的数值
    let value_part = our_result.stdout.trim().strip_prefix("fs.inode-nr = ").unwrap();
    let values: Vec<&str> = value_part.split('\t').collect();
    assert_eq!(
        values.len(),
        2,
        "fs.inode-nr 应包含2个制表符分隔的值，实际: {:?}",
        values
    );

    // 验证每个值都是数字
    for (i, v) in values.iter().enumerate() {
        assert!(
            v.parse::<u64>().is_ok(),
            "fs.inode-nr 的第 {} 个值应该是数字，实际: '{}'",
            i + 1,
            v
        );
    }
});

// 测试多值参数输出 - fs.dentry-state（包含制表符分隔的6个值）
// 注意：fs.dentry-state 的值是动态变化的，因此只验证输出格式，不比较具体值
basic_test!(test_multivalue_output_dentry_state, {
    let args = &["fs.dentry-state"];
    let our_result = run_sysctl_command(args);

    // 验证命令执行成功
    assert!(
        our_result.exit_code == 0,
        "命令应执行成功，退出码: {}",
        our_result.exit_code
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "fs.dentry-state = ",
        "输出应以 'fs.dentry-state = ' 开头",
    );

    // 验证输出包含制表符（多值参数特征）
    assert!(
        our_result.stdout.contains('\t'),
        "fs.dentry-state 输出应包含制表符分隔的多个值，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出格式：应该有6个制表符分隔的数值
    let value_part = our_result.stdout.trim().strip_prefix("fs.dentry-state = ").unwrap();
    let values: Vec<&str> = value_part.split('\t').collect();
    assert_eq!(
        values.len(),
        6,
        "fs.dentry-state 应包含6个制表符分隔的值，实际: {:?}",
        values
    );

    // 验证每个值都是数字
    for (i, v) in values.iter().enumerate() {
        assert!(
            v.parse::<i64>().is_ok(),
            "fs.dentry-state 的第 {} 个值应该是数字，实际: '{}'",
            i + 1,
            v
        );
    }
});

// 测试多值参数的 -n 选项输出（仅显示值）
// 验证多值参数在 -n 模式下的输出格式
compat_test!(test_multivalue_output_values_only, {
    let args = &["-n", "fs.file-nr"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_multivalue_output_values_only",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含参数名
    assert!(
        !our_result.stdout.contains("fs.file-nr"),
        "-n 模式输出不应包含参数名，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出包含制表符（多值参数特征）
    assert!(
        our_result.stdout.contains('\t'),
        "-n 模式下 fs.file-nr 输出应包含制表符分隔的多个值，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试多值参数的 -b 选项输出（二进制模式）
// 验证多值参数在 -b 模式下的输出格式
compat_test!(test_multivalue_output_binary_mode, {
    let args = &["-b", "fs.file-nr"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_multivalue_output_binary_mode",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不以换行符结尾
    assert!(
        !our_result.stdout.ends_with('\n'),
        "-b 模式输出不应以换行符结尾，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出不包含参数名
    assert!(
        !our_result.stdout.contains("fs.file-nr"),
        "-b 模式输出不应包含参数名，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试多个多值参数的输出
// 注意：这些参数的值是动态变化的，因此只验证输出格式，不比较具体值
basic_test!(test_multivalue_output_multiple_params, {
    let args = &["fs.file-nr", "fs.inode-nr"];
    let our_result = run_sysctl_command(args);

    // 验证命令执行成功
    assert!(
        our_result.exit_code == 0,
        "命令应执行成功，退出码: {}",
        our_result.exit_code
    );

    // 验证输出包含两个参数
    assert_output_contains(
        &our_result.stdout,
        "fs.file-nr = ",
        "输出应包含 'fs.file-nr = '",
    );
    assert_output_contains(
        &our_result.stdout,
        "fs.inode-nr = ",
        "输出应包含 'fs.inode-nr = '",
    );

    // 验证每行都包含制表符
    for line in our_result.stdout.lines() {
        assert!(
            line.contains('\t'),
            "每行输出应包含制表符分隔的多个值，实际: '{}'",
            line
        );
    }

    // 验证输出有两行
    let lines: Vec<&str> = our_result.stdout.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "输出应包含两行，实际: {}",
        lines.len()
    );
});

// 测试混合单值和多值参数的输出
// 验证同时读取单值和多值参数时的输出格式
compat_test!(test_multivalue_output_mixed_params, {
    let args = &["kernel.hostname", "fs.file-nr"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_multivalue_output_mixed_params",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出包含两个参数
    assert_output_contains(
        &our_result.stdout,
        "kernel.hostname = ",
        "输出应包含 'kernel.hostname = '",
    );
    assert_output_contains(
        &our_result.stdout,
        "fs.file-nr = ",
        "输出应包含 'fs.file-nr = '",
    );
});

// ============================================================================
// 14.5 特殊字符处理测试
// 需求: 6.1
//
// 测试包含空格、换行等特殊字符的参数输出
// ============================================================================

// 测试包含空格的参数值 - kernel.version
// kernel.version 的值通常包含多个空格分隔的字段
compat_test!(test_special_chars_spaces_in_value, {
    let args = &["kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_spaces_in_value",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出包含空格（kernel.version 的值通常包含空格）
    let value_part = our_result.stdout.trim().strip_prefix("kernel.version = ").unwrap_or("");
    assert!(
        value_part.contains(' '),
        "kernel.version 的值应包含空格，实际值: {:?}",
        value_part
    );
});

// 测试包含特殊字符的参数值 - kernel.core_pattern
// kernel.core_pattern 可能包含管道符、百分号等特殊字符
compat_test!(test_special_chars_pipe_and_percent, {
    let args = &["kernel.core_pattern"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_pipe_and_percent",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "kernel.core_pattern = ",
        "输出应以 'kernel.core_pattern = ' 开头",
    );
});

// 测试包含路径分隔符的参数值 - kernel.modprobe
// kernel.modprobe 的值是一个路径，包含斜杠
compat_test!(test_special_chars_path_separator, {
    let args = &["kernel.modprobe"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_path_separator",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出包含路径分隔符
    let value_part = our_result.stdout.trim().strip_prefix("kernel.modprobe = ").unwrap_or("");
    assert!(
        value_part.contains('/'),
        "kernel.modprobe 的值应包含路径分隔符 '/'，实际值: {:?}",
        value_part
    );
});

// 测试包含制表符分隔的多值参数 - kernel.printk
// kernel.printk 的值是多个数字，用制表符分隔
compat_test!(test_special_chars_tab_separated_values, {
    let args = &["kernel.printk"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_tab_separated_values",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出包含制表符
    assert!(
        our_result.stdout.contains('\t'),
        "kernel.printk 的值应包含制表符，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试包含特殊字符的参数值 - kernel.domainname
// kernel.domainname 可能包含括号等特殊字符（如 "(none)"）
compat_test!(test_special_chars_parentheses, {
    let args = &["kernel.domainname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_parentheses",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出格式正确
    assert_output_contains(
        &our_result.stdout,
        "kernel.domainname = ",
        "输出应以 'kernel.domainname = ' 开头",
    );
});

// 测试包含连字符的参数名 - fs.file-max
// 参数名中包含连字符
compat_test!(test_special_chars_hyphen_in_name, {
    let args = &["fs.file-max"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_hyphen_in_name",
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

// 测试包含下划线的参数名 - net.ipv4.ip_forward
// 参数名中包含下划线
compat_test!(test_special_chars_underscore_in_name, {
    let args = &["net.ipv4.ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_underscore_in_name",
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

// 测试多个包含特殊字符的参数
// 同时读取多个包含不同特殊字符的参数
compat_test!(test_special_chars_multiple_params, {
    let args = &["kernel.version", "kernel.core_pattern", "kernel.printk"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_multiple_params",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出包含所有参数
    assert_output_contains(
        &our_result.stdout,
        "kernel.version = ",
        "输出应包含 'kernel.version = '",
    );
    assert_output_contains(
        &our_result.stdout,
        "kernel.core_pattern = ",
        "输出应包含 'kernel.core_pattern = '",
    );
    assert_output_contains(
        &our_result.stdout,
        "kernel.printk = ",
        "输出应包含 'kernel.printk = '",
    );
});

// 测试 -n 选项与包含空格的参数值
// 验证 -n 模式下包含空格的值输出正确
compat_test!(test_special_chars_values_only_with_spaces, {
    let args = &["-n", "kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_values_only_with_spaces",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不包含参数名
    assert!(
        !our_result.stdout.contains("kernel.version"),
        "-n 模式输出不应包含参数名，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出包含空格（值本身包含空格）
    assert!(
        our_result.stdout.contains(' '),
        "-n 模式下 kernel.version 的值应包含空格，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试 -b 选项与包含空格的参数值
// 验证 -b 模式下包含空格的值输出正确（无换行符）
compat_test!(test_special_chars_binary_with_spaces, {
    let args = &["-b", "kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_binary_with_spaces",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不以换行符结尾
    assert!(
        !our_result.stdout.ends_with('\n'),
        "-b 模式输出不应以换行符结尾，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出包含空格（值本身包含空格）
    assert!(
        our_result.stdout.contains(' '),
        "-b 模式下 kernel.version 的值应包含空格，实际输出: {:?}",
        our_result.stdout
    );
});

// 测试 -b 选项与包含制表符的参数值
// 验证 -b 模式下包含制表符的值输出正确
compat_test!(test_special_chars_binary_with_tabs, {
    let args = &["-b", "kernel.printk"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_special_chars_binary_with_tabs",
        args,
        &our_result,
        &system_result,
    );

    // 验证输出不以换行符结尾
    assert!(
        !our_result.stdout.ends_with('\n'),
        "-b 模式输出不应以换行符结尾，实际输出: {:?}",
        our_result.stdout
    );

    // 验证输出包含制表符
    assert!(
        our_result.stdout.contains('\t'),
        "-b 模式下 kernel.printk 的值应包含制表符，实际输出: {:?}",
        our_result.stdout
    );
});
