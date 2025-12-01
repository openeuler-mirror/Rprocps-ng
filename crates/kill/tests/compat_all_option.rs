//! All 选项 (-a, --all) 兼容性测试
//!
//! 测试 kill 命令的 -a/--all 选项，该选项用于在按名称查找进程时
//! 不限制只查找当前用户的进程。
//!
//! # 注意
//!
//! 当前的 kill 实现只支持通过 PID 发送信号，不支持按进程名查找，
//! 因此这个选项目前只是占位实现，测试主要验证选项解析是否正确。
//!
//! # 测试覆盖
//!
//! - 基本功能：验证 -a 和 --all 选项可以被正确解析
//! - 组合选项：测试 -a 与其他选项的组合使用
//! - 错误处理：验证选项解析的正确性

mod common;

use common::{assert_results_compatible_with_log, run_kill_command, run_system_kill_command};

/// 测试 -a 选项的基本功能
///
/// 验证：
/// - -a 选项可以正确解析
/// - 与 PID 参数组合使用时正常工作
#[test]
fn test_all_option_basic() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_basic",
        args,
        &refactored,
        &native,
        "使用 -a 选项应该成功",
    );
}

/// 测试 --all 长选项
#[test]
fn test_all_long_option() {
    let pid = std::process::id().to_string();
    let args = &["--all", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_long_option",
        args,
        &refactored,
        &native,
        "使用 --all 选项应该成功",
    );
}

/// 测试 -a 选项与信号选项组合
#[test]
fn test_all_option_with_signal() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-s", "0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_with_signal",
        args,
        &refactored,
        &native,
        "-a 与 -s 组合应该正常工作",
    );
}

/// 测试 -a 选项与 verbose 选项组合
#[test]
fn test_all_option_with_verbose() {
    let pid = std::process::id().to_string();
    let args = &["-a", "--verbose", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_with_verbose",
        args,
        &refactored,
        &native,
        "-a 与 --verbose 组合应该正常工作",
    );
}

/// 测试 -a 选项与 -p 选项组合
#[test]
fn test_all_option_with_print_pid() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-p", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_with_print_pid",
        args,
        &refactored,
        &native,
        "-a 与 -p 组合应该正常工作",
    );
}

/// 测试 -a 选项与 -r 选项组合
#[test]
fn test_all_option_with_require_handler() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-r", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_with_require_handler",
        args,
        &refactored,
        &native,
        "-a 与 -r 组合应该正常工作",
    );
}

/// 测试 -a 选项与 -q 选项组合
#[test]
fn test_all_option_with_queue() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-q", "42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_with_queue",
        args,
        &refactored,
        &native,
        "-a 与 -q 组合应该正常工作",
    );
}

/// 测试 -a 选项与多个目标
#[test]
fn test_all_option_multiple_targets() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-0", &pid, &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_multiple_targets",
        args,
        &refactored,
        &native,
        "-a 与多个目标应该正常工作",
    );
}

/// 测试 -a 选项在选项组合中的位置
#[test]
fn test_all_option_position() {
    let pid = std::process::id().to_string();
    let args = &["-0", "-a", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_position",
        args,
        &refactored,
        &native,
        "-a 在不同位置应该正常工作",
    );
}

/// 测试 -a 选项与短选项组合
#[test]
fn test_all_option_short_combination() {
    let pid = std::process::id().to_string();
    let args = &["-a", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_all_option_short_combination",
        args,
        &refactored,
        &native,
        "-a 与短信号选项组合应该正常工作",
    );
}