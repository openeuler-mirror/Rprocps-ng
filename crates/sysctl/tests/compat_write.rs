//! sysctl 写入参数兼容性测试
//!
//! 测试写入内核参数功能与系统原生 sysctl 命令的兼容性。
//!
//! **注意：写入测试需要 root 权限**
//!
//! 大多数写入测试需要 root 权限才能执行，因为修改内核参数通常需要特权。
//! 在没有 root 权限的情况下运行这些测试，将会测试权限错误的处理是否与上游一致。
//!
//! 测试内容包括：
//! - -w name=value 写入格式
//! - name=value 直接赋值写入（无 -w）
//! - 写入权限错误
//! - -q/--quiet 静默模式
//! - --dry-run 模拟运行
//! - 写入多个参数
//!
//! _需求: 18.3_

#[macro_use]
mod common;

use common::{
    assert_results_compatible_with_log, run_sysctl_command, run_system_sysctl_command,
};

// 以下导入将在后续任务中使用
#[allow(unused_imports)]
use common::{
    assert_exit_code_compatible_with_log, assert_results_compatible_stdout_only_with_log,
};

// ============================================================================
// 辅助函数
// ============================================================================

/// 检查当前用户是否有 root 权限
#[allow(dead_code)]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

// ============================================================================
// 占位测试 - 验证模块结构正确
// ============================================================================

basic_test!(test_compat_write_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================
// 任务 11.2: 测试 -w name=value 写入格式
// _需求: 18.3_
// ============================================================================

// 测试 -w 选项写入不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_nonexistent_param, {
    let args = &["-w", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入深层不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_nonexistent_deep_param, {
    let args = &["-w", "this.does.not.exist.at.all=value123"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_nonexistent_deep_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入顶级不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_nonexistent_toplevel_param, {
    let args = &["-w", "nonexistent=value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_nonexistent_toplevel_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入需要权限的参数（非 root 用户）
// 验证权限错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_permission_denied, {
    // 跳过 root 用户的测试，因为 root 用户有权限写入
    if is_root() {
        eprintln!("跳过权限测试：当前用户是 root");
        return;
    }

    // 尝试写入 kernel.hostname，这需要 root 权限
    let args = &["-w", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致（权限错误）
    assert_exit_code_compatible_with_log(
        "test_write_permission_denied",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入 vm.swappiness（需要权限）
// 验证权限错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_vm_swappiness_permission, {
    // 跳过 root 用户的测试
    if is_root() {
        eprintln!("跳过权限测试：当前用户是 root");
        return;
    }

    let args = &["-w", "vm.swappiness=60"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_write_vm_swappiness_permission",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入 net.ipv4.ip_forward（需要权限）
// 验证权限错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_net_ipv4_permission, {
    // 跳过 root 用户的测试
    if is_root() {
        eprintln!("跳过权限测试：当前用户是 root");
        return;
    }

    let args = &["-w", "net.ipv4.ip_forward=0"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_write_net_ipv4_permission",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项使用斜杠分隔的参数名
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_slash_separated_nonexistent, {
    let args = &["-w", "nonexistent/parameter/xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_slash_separated_nonexistent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -w 选项写入多个不存在的参数（单个 -w 后跟多个参数）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_nonexistent_params, {
    let args = &["-w", "nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 11.3: 测试 name=value 直接赋值写入（无 -w）
// _需求: 18.3_
// ============================================================================

// 测试 name=value 直接赋值写入不存在的参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_nonexistent_param, {
    let args = &["nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入深层不存在的参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_nonexistent_deep_param, {
    let args = &["this.does.not.exist.at.all=value123"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_nonexistent_deep_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入顶级不存在的参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_nonexistent_toplevel_param, {
    let args = &["nonexistent=value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_nonexistent_toplevel_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入需要权限的参数（非 root 用户）
// 验证权限错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_permission_denied, {
    // 跳过 root 用户的测试，因为 root 用户有权限写入
    if is_root() {
        eprintln!("跳过权限测试：当前用户是 root");
        return;
    }

    // 尝试写入 kernel.hostname，这需要 root 权限
    let args = &["kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致（权限错误）
    assert_exit_code_compatible_with_log(
        "test_direct_write_permission_denied",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入使用斜杠分隔的参数名（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_slash_separated_nonexistent, {
    let args = &["nonexistent/parameter/xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_slash_separated_nonexistent",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入多个不存在的参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_multiple_nonexistent_params, {
    let args = &["nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_multiple_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入空值（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_empty_value, {
    let args = &["nonexistent.param="];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_empty_value",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 name=value 直接赋值写入值中包含等号（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_value_with_equals, {
    let args = &["nonexistent.param=value=with=equals"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_value_with_equals",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 11.4: 测试写入权限错误
// _需求: 18.3, 3.3_
// ============================================================================

// 测试写入只读参数（kernel.ostype）
// 即使是 root 用户也无法写入此参数
// 验证错误输出与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_write_readonly_kernel_ostype, {
    let args = &["-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_write_readonly_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入只读参数（kernel.osrelease）
// 即使是 root 用户也无法写入此参数
// 验证错误输出与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_write_readonly_kernel_osrelease, {
    let args = &["-w", "kernel.osrelease=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_write_readonly_kernel_osrelease",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入只读参数（kernel.version）
// 即使是 root 用户也无法写入此参数
// 验证错误输出与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_write_readonly_kernel_version, {
    let args = &["-w", "kernel.version=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_write_readonly_kernel_version",
        args,
        &our_result,
        &system_result,
    );
});

// 测试直接赋值写入只读参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_direct_write_readonly_kernel_ostype, {
    let args = &["kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_direct_write_readonly_kernel_ostype",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，其中一个是只读的
// 验证错误处理与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_write_mixed_readonly_and_writable, {
    // 跳过非 root 用户的测试，因为需要写入权限
    if !is_root() {
        eprintln!("跳过测试：需要 root 权限");
        return;
    }

    // 先保存当前 hostname
    let hostname_result = run_system_sysctl_command(&["kernel.hostname"]);
    let original_hostname = hostname_result
        .as_ref()
        .map(|r| {
            r.stdout
                .trim()
                .strip_prefix("kernel.hostname = ")
                .unwrap_or("")
                .to_string()
        })
        .unwrap_or_default();

    // 写入多个参数，其中 kernel.ostype 是只读的
    let args = &["-w", "kernel.hostname=testhost", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 恢复原始 hostname
    if !original_hostname.is_empty() {
        let _ = run_system_sysctl_command(&["-w", &format!("kernel.hostname={}", original_hostname)]);
    }

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_write_mixed_readonly_and_writable",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -e 选项写入只读参数
// 验证 -e 选项对只读参数错误的处理与系统命令一致
// _需求: 18.3, 3.3, 3.2_
compat_test!(test_write_readonly_with_ignore_errors, {
    let args = &["-e", "-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_write_readonly_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 11.5: 测试 -q/--quiet 静默模式
// _需求: 18.3_
// ============================================================================

// 测试 -q 选项与写入不存在的参数
// 验证静默模式下错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_write_nonexistent_param, {
    let args = &["-q", "-w", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --quiet 长选项与写入不存在的参数
// 验证静默模式下错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_long_write_nonexistent_param, {
    let args = &["--quiet", "-w", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_long_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与直接赋值写入不存在的参数（无 -w）
// 验证静默模式下错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_direct_write_nonexistent_param, {
    let args = &["-q", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_direct_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与写入只读参数
// 验证静默模式下错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_write_readonly_param, {
    let args = &["-q", "-w", "kernel.ostype=Test"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_quiet_write_readonly_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与写入需要权限的参数（非 root 用户）
// 验证静默模式下权限错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_write_permission_denied, {
    // 跳过 root 用户的测试，因为 root 用户有权限写入
    if is_root() {
        eprintln!("跳过权限测试：当前用户是 root");
        return;
    }

    let args = &["-q", "-w", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_quiet_write_permission_denied",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与写入多个不存在的参数
// 验证静默模式下错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_write_multiple_nonexistent_params, {
    let args = &["-q", "-w", "nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_write_multiple_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与 -e 选项组合
// 验证静默模式与忽略错误模式组合时的输出与系统命令一致
// _需求: 18.3, 3.2_
compat_test!(test_quiet_with_ignore_errors, {
    let args = &["-q", "-e", "-w", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -q 选项与 --dry-run 选项组合
// 验证静默模式与模拟运行模式组合时的输出与系统命令一致
// _需求: 18.3_
compat_test!(test_quiet_with_dry_run, {
    let args = &["-q", "--dry-run", "-w", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_quiet_with_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 11.6: 测试 --dry-run 模拟运行
// _需求: 18.3_
// ============================================================================

// 测试 --dry-run 选项写入存在的参数
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_existing_param, {
    let args = &["--dry-run", "-w", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_existing_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项直接赋值写入存在的参数（无 -w）
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_direct_write_existing_param, {
    let args = &["--dry-run", "kernel.hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_direct_write_existing_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项写入不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_nonexistent_param, {
    let args = &["--dry-run", "-w", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项直接赋值写入不存在的参数（无 -w）
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_direct_write_nonexistent_param, {
    let args = &["--dry-run", "nonexistent.parameter.xyz=testvalue"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_direct_write_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项写入多个参数（一个存在，一个不存在）
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_mixed_params, {
    let args = &["--dry-run", "-w", "kernel.hostname=testhost", "nonexistent.param=value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_mixed_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项写入深层不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_deep_nonexistent_param, {
    let args = &["--dry-run", "-w", "this.does.not.exist.at.all=value123"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_deep_nonexistent_param",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项使用斜杠分隔的参数名
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_slash_separated, {
    let args = &["--dry-run", "-w", "kernel/hostname=testhost"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_slash_separated",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项与 -e 选项组合
// 验证忽略错误模式下的输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_with_ignore_errors, {
    let args = &["--dry-run", "-e", "-w", "nonexistent.param=value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项写入多个不存在的参数
// 验证错误输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_multiple_nonexistent_params, {
    let args = &["--dry-run", "-w", "nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_multiple_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --dry-run 选项写入嵌套参数
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_dry_run_write_nested_param, {
    let args = &["--dry-run", "-w", "net.ipv4.ip_forward=1"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_dry_run_write_nested_param",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 任务 11.7: 测试写入多个参数
// _需求: 18.3_
// ============================================================================

// 测试使用多个 -w 选项写入多个参数
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_w_options, {
    let args = &["-w", "nonexistent.param1=value1", "-w", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_w_options",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入三个不存在的参数
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_three_nonexistent_params, {
    let args = &["-w", "nonexistent.param1=value1", "nonexistent.param2=value2", "nonexistent.param3=value3"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_three_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试直接赋值写入三个不存在的参数（无 -w）
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_direct_write_three_nonexistent_params, {
    let args = &["nonexistent.param1=value1", "nonexistent.param2=value2", "nonexistent.param3=value3"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_direct_write_three_nonexistent_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，混合使用点号和斜杠分隔符
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_mixed_separators, {
    let args = &["-w", "nonexistent.param1=value1", "nonexistent/param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_mixed_separators",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，其中一个值为空
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_with_empty_value, {
    let args = &["-w", "nonexistent.param1=", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_with_empty_value",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，值中包含等号
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_with_equals_in_value, {
    let args = &["-w", "nonexistent.param1=value=with=equals", "nonexistent.param2=normal"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_with_equals_in_value",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个只读参数
// 验证错误处理与系统命令一致
// _需求: 18.3, 3.3_
compat_test!(test_write_multiple_readonly_params, {
    let args = &["-w", "kernel.ostype=Test1", "kernel.osrelease=Test2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_write_multiple_readonly_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -e 选项写入多个不存在的参数
// 验证忽略错误模式下的输出与系统命令一致
// _需求: 18.3, 3.2_
compat_test!(test_write_multiple_with_ignore_errors, {
    let args = &["-e", "-w", "nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试使用 -e 选项写入多个只读参数
// 验证忽略错误模式下的输出与系统命令一致
// _需求: 18.3, 3.2, 3.3_
compat_test!(test_write_multiple_readonly_with_ignore_errors, {
    let args = &["-e", "-w", "kernel.ostype=Test1", "kernel.osrelease=Test2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_write_multiple_readonly_with_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，混合存在和不存在的参数
// 验证错误处理与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_mixed_existence, {
    let args = &["-w", "kernel.hostname=testhost", "nonexistent.param=value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 由于 kernel.hostname 需要权限，非 root 用户会得到权限错误
    // 只比较退出码
    assert_exit_code_compatible_with_log(
        "test_write_multiple_mixed_existence",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，使用 --dry-run 和 -q 组合
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_dry_run_quiet, {
    let args = &["--dry-run", "-q", "-w", "kernel.hostname=test1", "vm.swappiness=60"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_dry_run_quiet",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，使用 --dry-run 和 -e 组合
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_dry_run_ignore_errors, {
    let args = &["--dry-run", "-e", "-w", "nonexistent.param1=value1", "nonexistent.param2=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_dry_run_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个深层嵌套的不存在参数
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_deep_nested_params, {
    let args = &["-w", "this.is.a.very.deep.param=value1", "another.deep.nested.param=value2"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_deep_nested_params",
        args,
        &our_result,
        &system_result,
    );
});

// 测试写入多个参数，值中包含空格
// 验证输出与系统命令一致
// _需求: 18.3_
compat_test!(test_write_multiple_with_spaces_in_value, {
    let args = &["-w", "nonexistent.param1=value with spaces", "nonexistent.param2=another value"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_write_multiple_with_spaces_in_value",
        args,
        &our_result,
        &system_result,
    );
});
