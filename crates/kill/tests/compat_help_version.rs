//! 帮助和版本信息兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在帮助和版本信息方面的兼容性

mod common;

use common::*;

/// 检查是否应该运行兼容性测试
///
/// 只有在系统有原生 kill 命令时才运行兼容性测试
fn should_run_compatibility_tests() -> bool {
    has_system_kill()
}

/// 跳过测试的宏（如果没有系统 kill 命令）
macro_rules! skip_if_no_system_kill {
    () => {
        if !should_run_compatibility_tests() {
            eprintln!("跳过兼容性测试：系统没有 /bin/kill 命令");
            return;
        }
    };
}

#[test]
fn test_help_exit_code() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["--help"]);
    let system_result = run_system_kill_command(&["--help"]).unwrap();

    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "帮助命令的退出码应该与系统命令一致"
    );
}

#[test]
fn test_version_exit_code() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["--version"]);
    let system_result = run_system_kill_command(&["--version"]).unwrap();

    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "版本命令的退出码应该与系统命令一致"
    );
}