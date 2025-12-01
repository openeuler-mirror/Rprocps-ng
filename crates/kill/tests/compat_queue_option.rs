//! 队列选项 (-q, --queue) 兼容性测试
//!
//! 测试 kill 命令的 -q/--queue 选项，该选项使用 sigqueue(2) 系统调用
//! 发送信号并传递一个整数值给目标进程。
//!
//! # 测试覆盖
//!
//! - 基本功能：使用 -q 选项发送信号并传递值
//! - 参数解析：验证 -q 和 --queue 选项的参数解析
//! - 错误处理：测试无效参数、缺少参数等错误情况
//! - 限制：验证 sigqueue 只支持单个进程（不支持进程组）
//! - 组合选项：测试 -q 与其他选项的组合使用

mod common;

use common::{assert_results_compatible_with_log, log_test_comparison, run_kill_command, run_system_kill_command};

/// 测试 -q 选项的基本功能
///
/// 验证：
/// - -q 选项可以正确解析整数值
/// - 使用 sigqueue 发送信号（虽然我们无法直接验证值是否传递）
#[test]
fn test_queue_option_basic() {
    let pid = std::process::id().to_string();
    let args = &["-q", "42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_basic",
        args,
        &refactored,
        &native,
        "使用 -q 选项应该成功",
    );
}

/// 测试 --queue 长选项
#[test]
fn test_queue_long_option() {
    let pid = std::process::id().to_string();
    let args = &["--queue", "123", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_long_option",
        args,
        &refactored,
        &native,
        "使用 --queue 选项应该成功",
    );
}

/// 测试 -q 选项缺少参数
#[test]
fn test_queue_option_missing_argument() {
    let args = &["-q"];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_missing_argument",
        args,
        &refactored,
        &native,
        "缺少参数应该失败",
    );
}

/// 测试 -q 选项使用无效的整数值
#[test]
fn test_queue_option_invalid_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "not_a_number", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_invalid_value",
        args,
        &refactored,
        &native,
        "无效的整数值应该失败",
    );
}

/// 测试 -q 选项使用负数值
#[test]
fn test_queue_option_negative_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "-42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_negative_value",
        args,
        &refactored,
        &native,
        "负数值应该被接受",
    );
}

/// 测试 -q 选项使用零值
#[test]
fn test_queue_option_zero_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "0", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_zero_value",
        args,
        &refactored,
        &native,
        "零值应该被接受",
    );
}

/// 测试 -q 选项使用大整数值
#[test]
fn test_queue_option_large_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "2147483647", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_large_value",
        args,
        &refactored,
        &native,
        "i32::MAX 应该被接受",
    );
}

/// 测试 -q 选项使用超出范围的值
#[test]
fn test_queue_option_out_of_range() {
    let pid = std::process::id().to_string();
    let args = &["-q", "9999999999999", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_out_of_range",
        args,
        &refactored,
        &native,
        "超出范围的值应该失败",
    );
}

/// 测试 -q 选项与 verbose 选项组合
#[test]
fn test_queue_option_with_verbose() {
    let pid = std::process::id().to_string();
    let args = &["-v", "-q", "42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    // 记录到日志
    log_test_comparison(
        "test_queue_option_with_verbose",
        args,
        &refactored,
        &native,
    );
    
    // 检查退出码
    assert_eq!(
        refactored.exit_code, native.exit_code,
        "-q 与 -v 组合应该正常工作\n退出码不匹配:\n  重构版本: {}\n  原生版本: {}",
        refactored.exit_code, native.exit_code
    );
    
    // 对于版本信息，只检查格式，不检查具体版本号
    // 格式应该是: "kill from util-linux X.Y.Z (with: sigqueue, pidfd)\n"
    assert!(
        refactored.stdout.starts_with("kill from util-linux "),
        "重构版本输出格式不正确: {}",
        refactored.stdout
    );
    assert!(
        refactored.stdout.contains("(with: sigqueue, pidfd)"),
        "重构版本输出应包含功能列表: {}",
        refactored.stdout
    );
    assert!(
        native.stdout.starts_with("kill from util-linux "),
        "原生版本输出格式不正确: {}",
        native.stdout
    );
    
    // 标准错误应该为空
    assert_eq!(
        refactored.stderr, native.stderr,
        "-q 与 -v 组合应该正常工作\n标准错误不匹配:\n  重构版本: {}\n  原生版本: {}",
        refactored.stderr, native.stderr
    );
}

/// 测试 -q 选项发送到不存在的进程
#[test]
fn test_queue_option_nonexistent_process() {
    let args = &["-q", "42", "999999"];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_nonexistent_process",
        args,
        &refactored,
        &native,
        "发送到不存在的进程应该失败",
    );
}

/// 测试 -q 选项与多个目标
#[test]
fn test_queue_option_multiple_targets() {
    let pid = std::process::id().to_string();
    let args = &["-q", "42", "-0", &pid, &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_multiple_targets",
        args,
        &refactored,
        &native,
        "应该成功发送到两个目标",
    );
}

/// 测试 --queue 选项使用等号语法
#[test]
fn test_queue_option_equals_syntax() {
    let pid = std::process::id().to_string();
    let args = &["--queue=42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_equals_syntax",
        args,
        &refactored,
        &native,
        "等号语法应该被支持",
    );
}

/// 测试 -q 选项与 -p 选项组合
///
/// -p 选项只打印 PID 不发送信号，与 -q 组合时应该忽略 -q
#[test]
fn test_queue_option_with_print_pid() {
    let pid = std::process::id().to_string();
    let args = &["-p", "-q", "42", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_with_print_pid",
        args,
        &refactored,
        &native,
        "-p 与 -q 组合应该只打印 PID",
    );
}

/// 测试 -q 选项的边界值 - i32::MIN
#[test]
fn test_queue_option_boundary_min() {
    let pid = std::process::id().to_string();
    let args = &["-q", "-2147483648", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_boundary_min",
        args,
        &refactored,
        &native,
        "i32::MIN 应该被接受",
    );
}

/// 测试 -q 选项的边界值 - i32::MAX
#[test]
fn test_queue_option_boundary_max() {
    let pid = std::process::id().to_string();
    let args = &["-q", "2147483647", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_boundary_max",
        args,
        &refactored,
        &native,
        "i32::MAX 应该被接受",
    );
}

/// 测试 -q 选项使用十六进制值（应该失败）
#[test]
fn test_queue_option_hex_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "0x42", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_hex_value",
        args,
        &refactored,
        &native,
        "十六进制格式不应该被接受",
    );
}

/// 测试 -q 选项使用浮点数（应该失败）
#[test]
fn test_queue_option_float_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "42.5", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_float_value",
        args,
        &refactored,
        &native,
        "浮点数不应该被接受",
    );
}

/// 测试 -q 选项使用空字符串（应该失败）
#[test]
fn test_queue_option_empty_value() {
    let pid = std::process::id().to_string();
    let args = &["-q", "", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_empty_value",
        args,
        &refactored,
        &native,
        "空字符串不应该被接受",
    );
}

/// 测试 -q 选项重复使用（后面的值应该覆盖前面的）
#[test]
fn test_queue_option_repeated() {
    let pid = std::process::id().to_string();
    let args = &["-q", "10", "-q", "20", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_repeated",
        args,
        &refactored,
        &native,
        "应该使用最后一个值",
    );
}

/// 测试 -q 选项与 -r 选项组合
#[test]
fn test_queue_option_with_require_handler() {
    let pid = std::process::id().to_string();
    let args = &["-r", "-q", "42", "-0", &pid];
    
    let refactored = run_kill_command(args);
    let native = run_system_kill_command(args).expect("系统 kill 命令不可用");
    
    assert_results_compatible_with_log(
        "test_queue_option_with_require_handler",
        args,
        &refactored,
        &native,
        "-r 与 -q 组合应该正常工作",
    );
}