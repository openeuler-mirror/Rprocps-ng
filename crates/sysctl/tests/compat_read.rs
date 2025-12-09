//! sysctl 读取参数兼容性测试
//!
//! 测试读取内核参数功能与系统原生 sysctl 命令的兼容性。
//!
//! 测试内容包括：
//! - 读取单个参数
//! - 读取多个参数
//! - 读取不存在的参数
//! - -n/--values 仅显示值
//! - -N/--names 仅显示名称
//! - 点号分隔的参数名（如 kernel.hostname）
//! - 斜杠分隔的参数名（如 kernel/hostname）
//!
//! _需求: 18.1_

#[macro_use]
mod common;

use common::{
    assert_results_compatible_with_log, run_sysctl_command, run_system_sysctl_command,
};

// 以下导入将在后续任务中使用
#[allow(unused_imports)]
use common::assert_exit_code_compatible_with_log;

// 占位测试 - 验证模块结构正确
// 后续任务将添加具体的兼容性测试
basic_test!(test_compat_read_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================
// 任务 9.2: 测试读取单个已知参数（如 kernel.hostname）
// _需求: 18.1_
// ============================================================================

// 测试读取 kernel.hostname 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_kernel_hostname, {
    let args = &["kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_kernel_hostname",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取 kernel.ostype 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_kernel_ostype, {
    let args = &["kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取 kernel.osrelease 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_kernel_osrelease, {
    let args = &["kernel.osrelease"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_kernel_osrelease",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取 kernel.version 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_kernel_version, {
    let args = &["kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_kernel_version",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 9.3: 测试读取多个参数
// _需求: 18.1_
// ============================================================================

// 测试读取两个参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_two_params, {
    let args = &["kernel.hostname", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_two_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取三个参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_three_params, {
    let args = &["kernel.hostname", "kernel.ostype", "kernel.osrelease"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_three_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取多个参数（包含 kernel.version）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_multiple_kernel_params, {
    let args = &["kernel.hostname", "kernel.ostype", "kernel.osrelease", "kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_multiple_kernel_params",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 9.4: 测试读取不存在的参数
// _需求: 18.1, 3.2_
// ============================================================================

// 测试读取不存在的参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_nonexistent_param, {
    let args = &["nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取另一个不存在的参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_nonexistent_param_deep_path, {
    let args = &["this.does.not.exist.at.all"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_nonexistent_param_deep_path",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取不存在的顶级参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_nonexistent_toplevel_param, {
    let args = &["nonexistent"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_nonexistent_toplevel_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合读取存在和不存在的参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_mixed_existent_nonexistent_params, {
    let args = &["kernel.hostname", "nonexistent.param", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_mixed_existent_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 9.5: 测试 -n/--values 仅显示值
// _需求: 18.1_
// ============================================================================

// 测试 -n 选项读取单个参数（仅显示值）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_values_only_short_option, {
    let args = &["-n", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_short_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --values 长选项读取单个参数（仅显示值）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_values_only_long_option, {
    let args = &["--values", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_long_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -n 选项读取多个参数（仅显示值）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_values_only_multiple_params, {
    let args = &["-n", "kernel.hostname", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_multiple_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -n 选项读取 kernel.osrelease 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_values_only_osrelease, {
    let args = &["-n", "kernel.osrelease"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_osrelease",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -n 选项读取 kernel.version 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_values_only_version, {
    let args = &["-n", "kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_version",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -n 选项读取不存在的参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_values_only_nonexistent_param, {
    let args = &["-n", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_values_only_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 9.6: 测试 -N/--names 仅显示名称
// _需求: 18.1_
// ============================================================================

// 测试 -N 选项读取单个参数（仅显示名称）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_names_only_short_option, {
    let args = &["-N", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_short_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --names 长选项读取单个参数（仅显示名称）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_names_only_long_option, {
    let args = &["--names", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_long_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -N 选项读取多个参数（仅显示名称）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_names_only_multiple_params, {
    let args = &["-N", "kernel.hostname", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_multiple_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -N 选项读取 kernel.osrelease 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_names_only_osrelease, {
    let args = &["-N", "kernel.osrelease"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_osrelease",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -N 选项读取 kernel.version 参数
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_names_only_version, {
    let args = &["-N", "kernel.version"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_version",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -N 选项读取不存在的参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_names_only_nonexistent_param, {
    let args = &["-N", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_names_only_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 9.7: 测试使用点号分隔的参数名（如 kernel.hostname）
// _需求: 18.1_
// ============================================================================

// 测试使用点号分隔的深层参数名（net.ipv4.ip_forward）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_net_ipv4, {
    let args = &["net.ipv4.ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_net_ipv4",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用点号分隔的参数名（vm.swappiness）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_vm_swappiness, {
    let args = &["vm.swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_vm_swappiness",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用点号分隔的参数名（fs.file-max）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_fs_file_max, {
    let args = &["fs.file-max"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_fs_file_max",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用点号分隔的多层参数名（net.core.somaxconn）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_net_core, {
    let args = &["net.core.somaxconn"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_net_core",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -n 选项和点号分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_with_values_only, {
    let args = &["-n", "net.ipv4.ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_with_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -N 选项和点号分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_dotted_param_with_names_only, {
    let args = &["-N", "vm.swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_dotted_param_with_names_only",
        args,
        &our_result,
        &system_result,
    );
});


// ============================================================================
// 任务 9.8: 测试使用斜杠分隔的参数名（如 kernel/hostname）
// _需求: 18.1_
// ============================================================================

// 测试使用斜杠分隔的参数名（kernel/hostname）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_kernel_hostname, {
    let args = &["kernel/hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_kernel_hostname",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的参数名（kernel/ostype）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_kernel_ostype, {
    let args = &["kernel/ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的深层参数名（net/ipv4/ip_forward）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_net_ipv4, {
    let args = &["net/ipv4/ip_forward"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_net_ipv4",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的参数名（vm/swappiness）
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_vm_swappiness, {
    let args = &["vm/swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_vm_swappiness",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -n 选项和斜杠分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_with_values_only, {
    let args = &["-n", "kernel/hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_with_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -N 选项和斜杠分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_slash_param_with_names_only, {
    let args = &["-N", "vm/swappiness"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_with_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的不存在参数
// 验证输出与系统命令一致
// _需求: 18.1, 3.2_
compat_test!(test_read_slash_param_nonexistent, {
    let args = &["nonexistent/parameter/xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_slash_param_nonexistent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合使用点号和斜杠分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.1_
compat_test!(test_read_mixed_dot_slash_params, {
    let args = &["kernel.hostname", "kernel/ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_read_mixed_dot_slash_params",
        args,
        &our_result,
        &system_result,
    );
});
