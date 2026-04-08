//! 错误处理兼容性测试
//!
//! 本测试模块验证 skill 工具的错误处理与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖各种错误场景：无效信号、不存在的用户、无效 PID、缺少参数等。

use compat_test::Comparator;

/// 测试无效信号名称 - 不存在的信号名
#[test]
fn test_invalid_signal_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_name", &["-s", "INVALID"]);
}

/// 测试无效信号名称 - 拼写错误的信号名
#[test]
fn test_invalid_signal_name_typo() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_name_typo", &["-s", "TRM"]);
}

/// 测试无效信号名称 - 空字符串
#[test]
fn test_invalid_signal_empty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_empty", &["-s", ""]);
}

/// 测试无效信号编号 - 超出范围的正数
#[test]
fn test_invalid_signal_number_too_large() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_number_too_large", &["-s", "999"]);
}

/// 测试无效信号编号 - 负数
#[test]
fn test_invalid_signal_number_negative() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_number_negative", &["-s", "-1"]);
}

/// 测试无效信号编号 - 非数字字符
#[test]
fn test_invalid_signal_number_non_numeric() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_signal_number_non_numeric", &["-s", "abc"]);
}

/// 测试不存在的用户 - 明显不存在的用户名
#[test]
fn test_nonexistent_user() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_nonexistent_user", &["-u", "nonexistentuser999"]);
}

/// 测试不存在的用户 - 空用户名
#[test]
fn test_empty_username() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_empty_username", &["-u", ""]);
}

/// 测试无效 PID 格式 - 非数字字符
#[test]
fn test_invalid_pid_format_non_numeric() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_pid_format_non_numeric", &["-p", "abc"]);
}

/// 测试无效 PID 格式 - 负数
#[test]
fn test_invalid_pid_format_negative() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_pid_format_negative", &["-p", "-1"]);
}

/// 测试无效 PID 格式 - 零
#[test]
fn test_invalid_pid_format_zero() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_pid_format_zero", &["-p", "0"]);
}

/// 测试不存在的 PID - 明显不存在的进程 ID
#[test]
fn test_nonexistent_pid() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_nonexistent_pid", &["-p", "999999"]);
}

/// 测试不存在的 PID - 超大数字
#[test]
fn test_nonexistent_pid_large() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_nonexistent_pid_large", &["-p", "9999999"]);
}

/// 测试缺少参数 - -s 选项缺少信号值
#[test]
fn test_missing_signal_argument() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_missing_signal_argument", &["-s"]);
}

/// 测试缺少参数 - -u 选项缺少用户名
#[test]
fn test_missing_user_argument() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_missing_user_argument", &["-u"]);
}

/// 测试缺少参数 - -p 选项缺少 PID
#[test]
fn test_missing_pid_argument() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_missing_pid_argument", &["-p"]);
}

/// 测试缺少参数 - -t 选项缺少终端名
#[test]
fn test_missing_tty_argument() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_missing_tty_argument", &["-t"]);
}

/// 测试缺少参数 - -c 选项缺少命令名
#[test]
fn test_missing_command_argument() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_missing_command_argument", &["-c"]);
}

/// 测试无效选项 - 不存在的短选项
#[test]
fn test_invalid_option_short() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_option_short", &["-x"]);
}

/// 测试无效选项 - 不存在的长选项
#[test]
fn test_invalid_option_long() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_option_long", &["--invalid"]);
}

/// 测试未指定选择条件 - 只有信号没有目标
#[test]
fn test_no_selection_criteria_with_signal() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_selection_criteria_with_signal", &["-s", "TERM"]);
}

/// 测试未指定选择条件 - 只有详细模式没有目标
#[test]
fn test_no_selection_criteria_with_verbose() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_selection_criteria_with_verbose", &["-v"]);
}

/// 测试未指定选择条件 - 只有模拟模式没有目标
#[test]
fn test_no_selection_criteria_with_no_action() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_no_selection_criteria_with_no_action", &["-n"]);
}

/// 测试无效终端名称 - 不存在的终端
#[test]
fn test_invalid_tty_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_invalid_tty_name", &["-t", "invalid999", "-n"]);
}

/// 测试无效命令名称 - 空命令名
#[test]
fn test_empty_command_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_empty_command_name", &["-c", "", "-n"]);
}
