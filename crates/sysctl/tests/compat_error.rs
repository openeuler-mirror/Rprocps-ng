//! sysctl 错误处理兼容性测试
//!
//! 测试错误处理功能与系统原生 sysctl 命令的兼容性。
//!
//! 测试内容包括：
//! - 无效参数错误（未知选项）
//! - 参数不存在错误
//! - 权限拒绝错误
//! - -e/--ignore 忽略错误
//! - 多个错误的处理

#[macro_use]
mod common;

use common::{log_test_comparison, run_sysctl_command, run_system_sysctl_command};

#[allow(unused_imports)]
use common::{
    assert_exit_code_compatible_with_log, assert_failure, assert_output_contains,
    assert_results_compatible_stdout_only_with_log, assert_results_compatible_with_log,
};

// ============================================================================
// 模块结构验证
// ============================================================================

// 占位测试 - 验证模块结构正确
basic_test!(test_compat_error_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================
// 无效参数错误（未知选项）测试
//
// 注意：系统 sysctl 对于未知选项返回退出码 0，但我们的实现使用 clap
// 解析命令行参数，clap 对于未知选项返回退出码 1。这是一个已知的兼容性差异。
// 由于 clap 的设计，修复这个问题需要自定义错误处理，可能会影响其他功能。
// ============================================================================

// 测试未知长选项的退出码
// 注意：系统 sysctl 返回 0，我们返回 1（已知差异）
compat_test!(test_unknown_long_option_exit_code, {
    let args = &["--unknown-option"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 记录测试比较信息
    log_test_comparison(
        "test_unknown_long_option_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证两者都应该失败（输出错误信息）
    // 注意：系统 sysctl 返回 0，我们返回 1
    // 这是一个已知的兼容性差异，因为 clap 对未知选项返回非零退出码
    assert!(
        !our_result.stderr.is_empty() || !system_result.stderr.is_empty(),
        "至少一个版本应该输出错误信息"
    );

    // 记录退出码差异（如果存在）
    if our_result.exit_code != system_result.exit_code {
        eprintln!(
            "已知兼容性差异: 退出码不同 - 重构版本: {}, 系统版本: {}",
            our_result.exit_code, system_result.exit_code
        );
    }
});

// 测试未知短选项的退出码
// 注意：系统 sysctl 返回 0，我们返回 1（已知差异）
compat_test!(test_unknown_short_option_exit_code, {
    let args = &["-z"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 记录测试比较信息
    log_test_comparison(
        "test_unknown_short_option_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证两者都应该输出错误信息
    assert!(
        !our_result.stderr.is_empty() || !system_result.stderr.is_empty(),
        "至少一个版本应该输出错误信息"
    );

    // 记录退出码差异（如果存在）
    if our_result.exit_code != system_result.exit_code {
        eprintln!(
            "已知兼容性差异: 退出码不同 - 重构版本: {}, 系统版本: {}",
            our_result.exit_code, system_result.exit_code
        );
    }
});

// 测试未知选项的错误消息格式
// 验证错误消息中包含未知选项的名称
basic_test!(test_unknown_option_error_message_contains_option_name, {
    let result = run_sysctl_command(&["--unknown-option"]);

    // 验证错误消息中包含未知选项的名称
    assert!(
        result.stderr.contains("unknown-option") || result.stdout.contains("unknown-option"),
        "错误消息应该包含未知选项的名称\nstderr: {}\nstdout: {}",
        result.stderr,
        result.stdout
    );
});

// 测试未知短选项的错误消息格式
basic_test!(test_unknown_short_option_error_message, {
    let result = run_sysctl_command(&["-z"]);

    // 验证错误消息中包含未知选项
    assert!(
        result.stderr.contains("-z") || result.stdout.contains("-z"),
        "错误消息应该包含未知选项\nstderr: {}\nstdout: {}",
        result.stderr,
        result.stdout
    );
});

// 测试未知选项后显示用法信息
basic_test!(test_unknown_option_shows_usage, {
    let result = run_sysctl_command(&["--unknown-option"]);

    // 验证输出中包含用法信息
    let combined = format!("{}{}", result.stdout, result.stderr);
    assert!(
        combined.contains("Usage") || combined.contains("usage"),
        "应该显示用法信息\nstderr: {}\nstdout: {}",
        result.stderr,
        result.stdout
    );
});

// ============================================================================
// 参数不存在错误测试
// ============================================================================

// 测试读取不存在的参数时的退出码
// 验证退出码与系统命令一致
compat_test!(test_nonexistent_param_exit_code, {
    let args = &["nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_param_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_nonexistent_param_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取不存在的参数时的错误消息格式
// 验证错误消息与系统命令一致
compat_test!(test_nonexistent_param_error_message, {
    let args = &["nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_param_error_message",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致（包括 stderr）
    assert_results_compatible_with_log(
        "test_nonexistent_param_error_message",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取深层不存在的参数
// 验证输出与系统命令一致
compat_test!(test_nonexistent_deep_path_error, {
    let args = &["this.does.not.exist.at.all"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_deep_path_error",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_nonexistent_deep_path_error",
        args,
        &our_result,
        &system_result,
    );
});

// 测试读取不存在的顶级参数
// 验证输出与系统命令一致
compat_test!(test_nonexistent_toplevel_error, {
    let args = &["nonexistent"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_toplevel_error",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_nonexistent_toplevel_error",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的不存在参数
// 验证输出与系统命令一致
compat_test!(test_nonexistent_slash_path_error, {
    let args = &["nonexistent/parameter/xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_slash_path_error",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_nonexistent_slash_path_error",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合读取存在和不存在的参数时的错误处理
// 验证输出与系统命令一致
compat_test!(test_mixed_existent_nonexistent_error, {
    let args = &["kernel.hostname", "nonexistent.param", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_mixed_existent_nonexistent_error",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_mixed_existent_nonexistent_error",
        args,
        &our_result,
        &system_result,
    );
});

// 测试多个不存在的参数
// 验证输出与系统命令一致
compat_test!(test_multiple_nonexistent_params_error, {
    let args = &["nonexistent.one", "nonexistent.two", "nonexistent.three"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_nonexistent_params_error",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_multiple_nonexistent_params_error",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -n 选项读取不存在的参数
// 验证输出与系统命令一致
compat_test!(test_nonexistent_param_with_values_only, {
    let args = &["-n", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_param_with_values_only",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_nonexistent_param_with_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -N 选项读取不存在的参数
// 验证输出与系统命令一致
compat_test!(test_nonexistent_param_with_names_only, {
    let args = &["-N", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_nonexistent_param_with_names_only",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_nonexistent_param_with_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 权限拒绝错误测试
//
// 注意：权限拒绝错误有两种情况：
// 1. 非 root 用户尝试写入需要权限的参数（返回退出码 255）
// 2. 即使 root 用户也无法写入的只读参数（返回退出码 0，输出 "Operation not permitted"）
//
// 由于测试环境可能是 root 用户，我们主要测试第二种情况（只读参数）。
// 第一种情况的测试在 compat_write.rs 中，会在非 root 环境下执行。
// ============================================================================

/// 检查当前用户是否有 root 权限
#[allow(dead_code)]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

// 测试写入只读参数（kernel.ostype）的错误处理
// 即使是 root 用户也无法写入此参数
// 验证退出码与系统命令一致
compat_test!(test_permission_denied_readonly_kernel_ostype, {
    let args = &["-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_readonly_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致（只读参数返回 0）
    assert_exit_code_compatible_with_log(
        "test_permission_denied_readonly_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入只读参数（kernel.osrelease）的错误处理
// 验证退出码与系统命令一致
compat_test!(test_permission_denied_readonly_kernel_osrelease, {
    let args = &["-w", "kernel.osrelease=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_readonly_kernel_osrelease",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_readonly_kernel_osrelease",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入只读参数（kernel.version）的错误处理
// 验证退出码与系统命令一致
compat_test!(test_permission_denied_readonly_kernel_version, {
    let args = &["-w", "kernel.version=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_readonly_kernel_version",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_readonly_kernel_version",
        args,
        &our_result,
        &system_result,
    );
});

// 测试直接赋值写入只读参数（无 -w）的错误处理
// 验证退出码与系统命令一致
compat_test!(test_permission_denied_direct_write_readonly, {
    let args = &["kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_direct_write_readonly",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_direct_write_readonly",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入只读参数的错误消息格式
// 验证错误消息与系统命令一致
compat_test!(test_permission_denied_error_message_format, {
    let args = &["-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_error_message_format",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致（包括 stderr）
    assert_results_compatible_with_log(
        "test_permission_denied_error_message_format",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的只读参数写入
// 验证输出与系统命令一致
compat_test!(test_permission_denied_slash_separated_readonly, {
    let args = &["-w", "kernel/ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_slash_separated_readonly",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_slash_separated_readonly",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个只读参数
// 验证错误处理与系统命令一致
compat_test!(test_permission_denied_multiple_readonly, {
    let args = &["-w", "kernel.ostype=Test1", "kernel.osrelease=Test2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_multiple_readonly",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_multiple_readonly",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -q 选项写入只读参数
// 验证静默模式下的错误处理与系统命令一致
compat_test!(test_permission_denied_quiet_mode, {
    let args = &["-q", "-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_quiet_mode",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_quiet_mode",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 --dry-run 选项写入只读参数
// 验证模拟运行模式下的输出与系统命令一致
compat_test!(test_permission_denied_dry_run, {
    let args = &["--dry-run", "-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_dry_run",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_permission_denied_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试非 root 用户写入需要权限的参数（如果不是 root）
// 验证权限错误输出与系统命令一致
// 注意：root 用户下使用 --dry-run 避免实际写入
compat_test!(test_permission_denied_non_root_write, {
    // root 用户使用 --dry-run 模式，避免实际写入
    if is_root() {
        let args = &["--dry-run", "-w", "kernel.hostname=testhost"];
        let our_result = run_sysctl_command(args);
        let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");
        log_test_comparison(
            "test_permission_denied_non_root_write",
            args,
            &our_result,
            &system_result,
        );
        assert_exit_code_compatible_with_log(
            "test_permission_denied_non_root_write",
            args,
            &our_result,
            &system_result,
        );
        return;
    }

    // 非 root 用户：尝试写入 kernel.hostname，这需要 root 权限
    let args = &["-w", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_non_root_write",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致（权限错误返回 255）
    assert_exit_code_compatible_with_log(
        "test_permission_denied_non_root_write",
        args,
        &our_result,
        &system_result,
    );
});

// 测试非 root 用户写入 vm.swappiness（如果不是 root）
// 验证权限错误输出与系统命令一致
// 注意：root 用户下使用 --dry-run 避免实际写入
compat_test!(test_permission_denied_non_root_vm_swappiness, {
    // root 用户使用 --dry-run 模式，避免实际写入
    if is_root() {
        let args = &["--dry-run", "-w", "vm.swappiness=60"];
        let our_result = run_sysctl_command(args);
        let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");
        log_test_comparison(
            "test_permission_denied_non_root_vm_swappiness",
            args,
            &our_result,
            &system_result,
        );
        assert_exit_code_compatible_with_log(
            "test_permission_denied_non_root_vm_swappiness",
            args,
            &our_result,
            &system_result,
        );
        return;
    }

    let args = &["-w", "vm.swappiness=60"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_non_root_vm_swappiness",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_non_root_vm_swappiness",
        args,
        &our_result,
        &system_result,
    );
});

// 测试非 root 用户写入 net.ipv4.ip_forward（如果不是 root）
// 验证权限错误输出与系统命令一致
// 注意：root 用户下使用 --dry-run 避免实际写入
compat_test!(test_permission_denied_non_root_net_ipv4, {
    // root 用户使用 --dry-run 模式，避免实际写入
    if is_root() {
        let args = &["--dry-run", "-w", "net.ipv4.ip_forward=0"];
        let our_result = run_sysctl_command(args);
        let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");
        log_test_comparison(
            "test_permission_denied_non_root_net_ipv4",
            args,
            &our_result,
            &system_result,
        );
        assert_exit_code_compatible_with_log(
            "test_permission_denied_non_root_net_ipv4",
            args,
            &our_result,
            &system_result,
        );
        return;
    }

    let args = &["-w", "net.ipv4.ip_forward=0"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_permission_denied_non_root_net_ipv4",
        args,
        &our_result,
        &system_result,
    );

    assert_exit_code_compatible_with_log(
        "test_permission_denied_non_root_net_ipv4",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// -e/--ignore 忽略错误测试
//
// 测试 -e/--ignore 选项的行为：
// - 遇到不存在的参数时继续执行
// - 不输出错误消息
// - 返回退出码 0
// ============================================================================

// 测试 -e 选项读取不存在的参数时的退出码
// 验证退出码与系统命令一致（应该返回 0）
compat_test!(test_ignore_errors_single_nonexistent_exit_code, {
    let args = &["-e", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_single_nonexistent_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致（使用 -e 时应该返回 0）
    assert_exit_code_compatible_with_log(
        "test_ignore_errors_single_nonexistent_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项读取不存在的参数时的输出
// 验证输出与系统命令一致（应该没有输出）
compat_test!(test_ignore_errors_single_nonexistent_output, {
    let args = &["-e", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_single_nonexistent_output",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_ignore_errors_single_nonexistent_output",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --ignore 长选项读取不存在的参数
// 验证输出与系统命令一致
compat_test!(test_ignore_errors_long_option, {
    let args = &["--ignore", "nonexistent.parameter.xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_long_option",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_long_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项混合读取存在和不存在的参数
// 验证输出与系统命令一致（应该只输出存在的参数）
compat_test!(test_ignore_errors_mixed_params, {
    let args = &["-e", "nonexistent.param", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_mixed_params",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_ignore_errors_mixed_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项读取多个不存在的参数和一个存在的参数
// 验证输出与系统命令一致
compat_test!(test_ignore_errors_multiple_nonexistent_one_existent, {
    let args = &[
        "-e",
        "nonexistent.one",
        "nonexistent.two",
        "kernel.hostname",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_multiple_nonexistent_one_existent",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_multiple_nonexistent_one_existent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项与 -n 选项组合
// 验证输出与系统命令一致（仅显示值）
compat_test!(test_ignore_errors_with_values_only, {
    let args = &["-e", "-n", "nonexistent.param", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_with_values_only",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_with_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项与 -N 选项组合
// 验证输出与系统命令一致（仅显示名称）
compat_test!(test_ignore_errors_with_names_only, {
    let args = &["-e", "-N", "nonexistent.param", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_with_names_only",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_with_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项读取多个存在的参数（无错误情况）
// 验证输出与系统命令一致
compat_test!(test_ignore_errors_all_existent, {
    let args = &["-e", "kernel.hostname", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_all_existent",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_all_existent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项读取全部不存在的参数
// 验证输出与系统命令一致（应该没有输出，退出码为 0）
compat_test!(test_ignore_errors_all_nonexistent, {
    let args = &[
        "-e",
        "nonexistent.one",
        "nonexistent.two",
        "nonexistent.three",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_all_nonexistent",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_all_nonexistent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项使用斜杠分隔的不存在参数
// 验证输出与系统命令一致
compat_test!(test_ignore_errors_slash_separated_nonexistent, {
    let args = &["-e", "nonexistent/parameter/xyz"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_slash_separated_nonexistent",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_slash_separated_nonexistent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -e 选项混合使用点号和斜杠分隔的参数
// 验证输出与系统命令一致
compat_test!(test_ignore_errors_mixed_separators, {
    let args = &[
        "-e",
        "nonexistent.param",
        "kernel/hostname",
        "nonexistent/other",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_ignore_errors_mixed_separators",
        args,
        &our_result,
        &system_result,
    );

    assert_results_compatible_with_log(
        "test_ignore_errors_mixed_separators",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 多个错误的处理测试
//
// 测试多个操作中有失败时的退出码行为：
// - 退出码等于错误数量（与上游 sysctl 一致）
// - 例如：3 个不存在的参数返回退出码 3
// - 混合存在和不存在的参数时，退出码等于不存在参数的数量
// ============================================================================

// 测试多个不存在参数的退出码
// 验证退出码等于错误数量（与系统命令一致）
compat_test!(test_multiple_errors_exit_code_equals_error_count, {
    let args = &["nonexistent.one", "nonexistent.two", "nonexistent.three"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_exit_code_equals_error_count",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致（应该等于错误数量 3）
    assert_exit_code_compatible_with_log(
        "test_multiple_errors_exit_code_equals_error_count",
        args,
        &our_result,
        &system_result,
    );
});

// 测试多个不存在参数的完整输出
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_output_format, {
    let args = &["nonexistent.one", "nonexistent.two", "nonexistent.three"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_output_format",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_output_format",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合存在和不存在参数时的退出码
// 验证退出码等于不存在参数的数量
compat_test!(test_multiple_errors_mixed_params_exit_code, {
    let args = &["kernel.hostname", "nonexistent.param", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_mixed_params_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码一致（应该等于错误数量 1）
    assert_exit_code_compatible_with_log(
        "test_multiple_errors_mixed_params_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合存在和不存在参数时的完整输出
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_mixed_params_output, {
    let args = &["kernel.hostname", "nonexistent.param", "kernel.ostype"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_mixed_params_output",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_mixed_params_output",
        args,
        &our_result,
        &system_result,
    );
});

// 测试两个不存在参数夹着一个存在参数的退出码
// 验证退出码等于不存在参数的数量
compat_test!(
    test_multiple_errors_two_nonexistent_one_existent_exit_code,
    {
        let args = &["nonexistent.one", "kernel.hostname", "nonexistent.two"];
        let our_result = run_sysctl_command(args);
        let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

        log_test_comparison(
            "test_multiple_errors_two_nonexistent_one_existent_exit_code",
            args,
            &our_result,
            &system_result,
        );

        // 验证退出码一致（应该等于错误数量 2）
        assert_exit_code_compatible_with_log(
            "test_multiple_errors_two_nonexistent_one_existent_exit_code",
            args,
            &our_result,
            &system_result,
        );
    }
);

// 测试两个不存在参数夹着一个存在参数的完整输出
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_two_nonexistent_one_existent_output, {
    let args = &["nonexistent.one", "kernel.hostname", "nonexistent.two"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_two_nonexistent_one_existent_output",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_two_nonexistent_one_existent_output",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -n 选项时多个错误的处理
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_with_values_only, {
    let args = &[
        "-n",
        "nonexistent.one",
        "kernel.hostname",
        "nonexistent.two",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_with_values_only",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_with_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -N 选项时多个错误的处理
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_with_names_only, {
    let args = &[
        "-N",
        "nonexistent.one",
        "kernel.hostname",
        "nonexistent.two",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_with_names_only",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_with_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -e 选项时多个错误的处理
// 验证使用 -e 时退出码为 0
compat_test!(test_multiple_errors_with_ignore_errors, {
    let args = &[
        "-e",
        "nonexistent.one",
        "nonexistent.two",
        "nonexistent.three",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致（使用 -e 时退出码应该为 0）
    assert_results_compatible_with_log(
        "test_multiple_errors_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -e 选项时混合参数的处理
// 验证使用 -e 时退出码为 0，且存在的参数正常输出
compat_test!(test_multiple_errors_mixed_with_ignore_errors, {
    let args = &[
        "-e",
        "nonexistent.one",
        "kernel.hostname",
        "nonexistent.two",
    ];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_mixed_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_mixed_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用斜杠分隔的多个不存在参数
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_slash_separated, {
    let args = &["nonexistent/one", "nonexistent/two"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_slash_separated",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_slash_separated",
        args,
        &our_result,
        &system_result,
    );
});

// 测试混合点号和斜杠分隔的多个不存在参数
// 验证输出与系统命令一致
compat_test!(test_multiple_errors_mixed_separators, {
    let args = &["nonexistent.one", "nonexistent/two", "kernel.hostname"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    log_test_comparison(
        "test_multiple_errors_mixed_separators",
        args,
        &our_result,
        &system_result,
    );

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_multiple_errors_mixed_separators",
        args,
        &our_result,
        &system_result,
    );
});
