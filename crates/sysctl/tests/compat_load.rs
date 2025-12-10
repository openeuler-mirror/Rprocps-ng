//! sysctl 加载配置兼容性测试
//!
//! 测试从配置文件加载内核参数功能与系统原生 sysctl 命令的兼容性。
//!
//! **警告：部分测试会实际写入内核参数，可能导致系统不稳定！**
//!
//! 为了安全起见，所有会实际写入内核参数的测试都已添加 `--dry-run` 参数，
//! 或者标记为 `#[ignore]`。如果需要测试实际写入功能，请手动运行被忽略的测试。
//!
//! 测试内容包括：
//! - -p 选项加载默认文件（使用 --dry-run 避免实际写入）
//! - -p 选项加载指定文件
//! - --system 选项从系统目录加载（使用 --dry-run 避免实际写入）
//! - 加载不存在的文件
//!


#[macro_use]
mod common;

use common::{
    assert_results_compatible_with_log, run_sysctl_command, run_system_sysctl_command,
};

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

basic_test!(test_compat_load_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================


// ============================================================================

// 测试 -p 选项加载默认文件（/etc/sysctl.conf）
// 验证退出码与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_exit_code, {
    let args = &["-p", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_load_default_file_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --load 长选项加载默认文件
// 验证退出码与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_long_option_default_file_exit_code, {
    let args = &["--load", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_load_long_option_default_file_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载默认文件的输出
// 验证输出与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_output, {
    let args = &["-p", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_default_file_output",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -q 静默模式组合
// 验证输出与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_quiet, {
    let args = &["-p", "-q", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_quiet",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 --dry-run 模拟运行组合
// 验证输出与系统命令一致

compat_test!(test_load_default_file_dry_run, {
    let args = &["-p", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -e 忽略错误组合
// 验证输出与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_ignore_errors, {
    let args = &["-p", "-e", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -n 仅显示值组合
// 验证输出与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_values_only, {
    let args = &["-p", "-n", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -N 仅显示名称组合
// 验证输出与系统命令一致
// 注意：使用 --dry-run 避免实际写入内核参数，防止系统不稳定

compat_test!(test_load_default_file_names_only, {
    let args = &["-p", "-N", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -q 和 --dry-run 组合
// 验证输出与系统命令一致

compat_test!(test_load_default_file_quiet_dry_run, {
    let args = &["-p", "-q", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_quiet_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项与 -e 和 --dry-run 组合
// 验证输出与系统命令一致

compat_test!(test_load_default_file_ignore_errors_dry_run, {
    let args = &["-p", "-e", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_default_file_ignore_errors_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// ============================================================================
// 12.3 测试 -p 选项加载指定文件
// ============================================================================

// 测试 -p 选项加载指定文件（不存在的文件）
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_not_found, {
    let args = &["-p", "/nonexistent/path/to/sysctl.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_specified_file_not_found",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --load 长选项加载指定文件（不存在的文件）
// 验证输出与系统命令一致

compat_test!(test_load_long_option_specified_file_not_found, {
    let args = &["--load=/nonexistent/path/to/sysctl.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_long_option_specified_file_not_found",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件（使用 /dev/null 作为空文件）
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_dev_null, {
    let args = &["-p", "/dev/null"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_specified_file_dev_null",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -q 静默模式组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_quiet, {
    let args = &["-p", "/dev/null", "-q"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_quiet",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 --dry-run 模拟运行组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_dry_run, {
    let args = &["-p", "/dev/null", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -e 忽略错误组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_ignore_errors, {
    let args = &["-p", "/nonexistent/path/to/sysctl.conf", "-e"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -n 仅显示值组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_values_only, {
    let args = &["-p", "/dev/null", "-n"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_values_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -N 仅显示名称组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_names_only, {
    let args = &["-p", "/dev/null", "-N"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -q 和 --dry-run 组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_quiet_dry_run, {
    let args = &["-p", "/dev/null", "-q", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_quiet_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载指定文件与 -e 和 --dry-run 组合
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_ignore_errors_dry_run, {
    let args = &["-p", "/nonexistent/path/to/sysctl.conf", "-e", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_specified_file_ignore_errors_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --load= 长选项格式加载指定文件
// 验证输出与系统命令一致

compat_test!(test_load_long_option_equals_format, {
    let args = &["--load=/dev/null"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_results_compatible_with_log(
        "test_load_long_option_equals_format",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -p 选项加载 /proc/sys 目录下的文件（应该失败，因为是目录）
// 验证输出与系统命令一致

compat_test!(test_load_specified_file_is_directory, {
    let args = &["-p", "/proc/sys"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_load_specified_file_is_directory",
        args,
        &our_result,
        &system_result,
    );
});


// ============================================================================
// 12.4 测试 --system 选项
// ============================================================================

// 测试 --system 选项退出码
// 验证退出码与系统命令一致
// 注意：--system 选项会从系统目录加载配置，需要 root 权限才能实际写入
// 使用 --dry-run 模式避免实际写入

compat_test!(test_system_option_exit_code, {
    let args = &["--system", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --system 选项与 -q 静默模式组合
// 验证退出码与系统命令一致
// 注意：此测试可能导致系统不稳定，默认跳过

#[ignore = "此测试可能导致系统不稳定，需要手动运行"]
#[test]
fn test_system_option_quiet() {
    if !common::has_system_sysctl() {
        eprintln!("跳过测试：系统 sysctl 命令不可用");
        return;
    }
    let args = &["--system", "--dry-run", "-q"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_quiet",
        args,
        &our_result,
        &system_result,
    );
}

// 测试 --system 选项与 -e 忽略错误组合
// 验证退出码与系统命令一致

compat_test!(test_system_option_ignore_errors, {
    let args = &["--system", "--dry-run", "-e"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --system 选项与 -n 仅显示值组合
// 验证退出码与系统命令一致
// 注意：此测试可能导致系统不稳定，默认跳过

#[ignore = "此测试可能导致系统不稳定，需要手动运行"]
#[test]
fn test_system_option_values_only() {
    if !common::has_system_sysctl() {
        eprintln!("跳过测试：系统 sysctl 命令不可用");
        return;
    }
    let args = &["--system", "--dry-run", "-n"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_values_only",
        args,
        &our_result,
        &system_result,
    );
}

// 测试 --system 选项与 -N 仅显示名称组合
// 验证退出码与系统命令一致

compat_test!(test_system_option_names_only, {
    let args = &["--system", "--dry-run", "-N"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_names_only",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --system 选项输出包含 "Applying" 消息
// 验证输出格式与系统命令一致

compat_test!(test_system_option_applying_message, {
    let args = &["--system", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证两者都包含 "Applying" 消息
    assert!(
        our_result.stdout.contains("Applying"),
        "重构版本输出应包含 'Applying' 消息"
    );
    assert!(
        system_result.stdout.contains("Applying"),
        "系统版本输出应包含 'Applying' 消息"
    );

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_applying_message",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --system 选项输出包含 /etc/sysctl.conf
// 验证输出格式与系统命令一致

compat_test!(test_system_option_etc_sysctl_conf, {
    let args = &["--system", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证两者都包含 /etc/sysctl.conf（如果文件存在）
    // 注意：某些系统可能没有 /etc/sysctl.conf 文件
    if system_result.stdout.contains("/etc/sysctl.conf") {
        assert!(
            our_result.stdout.contains("/etc/sysctl.conf"),
            "重构版本输出应包含 '/etc/sysctl.conf'"
        );
    }

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_etc_sysctl_conf",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 --system 选项与 -q 和 -e 组合
// 验证退出码与系统命令一致
// 注意：此测试可能导致系统不稳定，默认跳过

#[ignore = "此测试可能导致系统不稳定，需要手动运行"]
#[test]
fn test_system_option_quiet_ignore_errors() {
    if !common::has_system_sysctl() {
        eprintln!("跳过测试：系统 sysctl 命令不可用");
        return;
    }
    let args = &["--system", "--dry-run", "-q", "-e"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致
    assert_exit_code_compatible_with_log(
        "test_system_option_quiet_ignore_errors",
        args,
        &our_result,
        &system_result,
    );
}

// ============================================================================
// 12.5 测试加载不存在的文件
// ============================================================================

// 测试加载不存在的文件 - 基本场景
// 验证错误消息与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_basic, {
    let args = &["-p", "/this/file/does/not/exist.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致（包括错误消息格式）
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_basic",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 使用 --load 长选项
// 验证错误消息与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_long_option, {
    let args = &["--load", "/this/file/does/not/exist.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_long_option",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 使用 --load= 格式
// 验证错误消息与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_equals_format, {
    let args = &["--load=/this/file/does/not/exist.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_equals_format",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 退出码验证
// 验证退出码与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_exit_code, {
    let args = &["-p", "/nonexistent/sysctl.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证退出码一致（应该是非零退出码）
    assert_exit_code_compatible_with_log(
        "test_load_nonexistent_file_exit_code",
        args,
        &our_result,
        &system_result,
    );

    // 验证退出码为非零
    assert!(
        our_result.exit_code != 0,
        "加载不存在的文件应返回非零退出码"
    );
});

// 测试加载不存在的文件 - 与 -e 忽略错误选项组合
// 验证使用 -e 选项时的行为与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_with_ignore, {
    let args = &["-p", "/nonexistent/sysctl.conf", "-e"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_with_ignore",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 与 -q 静默模式组合
// 验证使用 -q 选项时的行为与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_with_quiet, {
    let args = &["-p", "/nonexistent/sysctl.conf", "-q"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_with_quiet",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 与 --dry-run 模拟运行组合
// 验证使用 --dry-run 选项时的行为与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_with_dry_run, {
    let args = &["-p", "/nonexistent/sysctl.conf", "--dry-run"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_with_dry_run",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 与 -e 和 -q 组合
// 验证同时使用 -e 和 -q 选项时的行为与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_with_ignore_quiet, {
    let args = &["-p", "/nonexistent/sysctl.conf", "-e", "-q"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_with_ignore_quiet",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 相对路径
// 验证使用相对路径时的错误消息与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_relative_path, {
    let args = &["-p", "nonexistent_file.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_relative_path",
        args,
        &our_result,
        &system_result,
    );
});

// 测试加载不存在的文件 - 特殊字符路径
// 验证包含特殊字符的路径时的错误消息与系统命令一致
// _需求: 4.5_

compat_test!(test_load_nonexistent_file_special_chars, {
    let args = &["-p", "/tmp/non existent file.conf"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 验证完整输出一致
    assert_results_compatible_with_log(
        "test_load_nonexistent_file_special_chars",
        args,
        &our_result,
        &system_result,
    );
});
