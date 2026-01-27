//! snice 错误场景兼容性测试
//!
//! 本测试文件验证 snice 工具在各种错误场景下与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - 无参数测试
//! - 无效选项测试
//! - 缺少必需参数测试
//! - 无匹配进程测试
//!
//! ## 接口选择
//!
//! - 对于静态错误信息（如无效选项），使用 `compare_all` 接口
//! - 对于动态错误信息（如无匹配进程），使用 `compare_all` 接口
//!
//! ## 验证需求
//!
//! - 需求 10.1: 无参数测试
//! - 需求 10.2: 无效选项测试
//! - 需求 10.3: 缺少必需参数测试
//! - 需求 10.5: 无匹配进程测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 测试不提供任何参数
///
/// **验证需求：10.1**
///
/// 验证不提供任何参数时，错误处理与原生实现一致。
/// snice 需要至少一个 nice 值参数。
#[test]
fn test_no_arguments() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_no_arguments", &[]);
}

/// 测试无效的长选项
///
/// **验证需求：10.2**
///
/// 验证提供无效的长选项时，错误信息与原生实现一致。
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_invalid_long_option", &["--invalid-option"]);
}

/// 测试无效的短选项
///
/// **验证需求：10.2**
///
/// 验证提供无效的短选项时，错误信息与原生实现一致。
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_invalid_short_option", &["-x"]);
}

/// 测试 `-u` 选项缺少参数
///
/// **验证需求：10.3**
///
/// 验证 `-u` 选项后缺少用户名参数时，错误处理与原生实现一致。
#[test]
fn test_user_option_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_option_missing_argument", &["+5", "-u"]);
}

/// 测试 `-t` 选项缺少参数
///
/// **验证需求：10.3**
///
/// 验证 `-t` 选项后缺少终端参数时，错误处理与原生实现一致。
#[test]
fn test_tty_option_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_tty_option_missing_argument", &["+5", "-t"]);
}

/// 测试 `-c` 选项缺少参数
///
/// **验证需求：10.3**
///
/// 验证 `-c` 选项后缺少命令名参数时，错误处理与原生实现一致。
#[test]
fn test_command_option_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_option_missing_argument", &["+5", "-c"]);
}

/// 测试 `-p` 选项缺少参数
///
/// **验证需求：10.3**
///
/// 验证 `-p` 选项后缺少 PID 参数时，错误处理与原生实现一致。
#[test]
fn test_pid_option_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_option_missing_argument", &["+5", "-p"]);
}

/// 测试无匹配进程（不存在的命令名）
///
/// **验证需求：10.5**
///
/// 验证当命令选择器无法匹配任何进程时，退出码和标准错误与原生实现一致。
#[test]
fn test_no_matching_processes_command() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_no_matching_processes_command",
        &["+5", "-c", "nonexistent_command_xyz_12345"],
    );
}

/// 测试无匹配进程（不存在的用户）
///
/// **验证需求：10.5**
///
/// 验证当用户选择器无法匹配任何进程时，退出码和标准错误与原生实现一致。
#[test]
fn test_no_matching_processes_user() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_no_matching_processes_user",
        &["+5", "-u", "nonexistent_user_xyz_12345"],
    );
}

/// 测试无匹配进程（不存在的终端）
///
/// **验证需求：10.5**
///
/// 验证当终端选择器无法匹配任何进程时，退出码和标准错误与原生实现一致。
#[test]
fn test_no_matching_processes_tty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_no_matching_processes_tty",
        &["+5", "-t", "nonexistent_tty_999"],
    );
}

/// 测试无匹配进程（不存在的 PID）
///
/// **验证需求：10.5**
///
/// 验证当 PID 选择器无法匹配任何进程时，退出码和标准错误与原生实现一致。
#[test]
fn test_no_matching_processes_pid() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_no_matching_processes_pid", &["+5", "-p", "999999999"]);
}

/// 测试仅提供选择器但无 nice 值
///
/// **验证需求：10.1**
///
/// 验证仅提供选择器选项但不提供 nice 值时，错误处理与原生实现一致。
#[test]
fn test_selector_without_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_selector_without_adjustment", &["-u", &user]);
}

/// 测试多个无效选项
///
/// **验证需求：10.2**
///
/// 验证提供多个无效选项时，错误信息与原生实现一致。
#[test]
fn test_multiple_invalid_options() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_multiple_invalid_options",
        &["--invalid1", "--invalid2"],
    );
}

/// 测试无效的 nice 值格式（字母开头）
///
/// **验证需求：10.2**
///
/// 验证提供无效的 nice 值格式时，错误处理与原生实现一致。
#[test]
fn test_invalid_adjustment_format() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_invalid_adjustment_format", &["abc", "-u", &user]);
}

/// 测试空字符串作为参数
///
/// **验证需求：10.2**
///
/// 验证提供空字符串作为参数时，错误处理与原生实现一致。
#[test]
fn test_empty_string_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_empty_string_argument", &[""]);
}

/// 测试 nice 值后缺少选择器
///
/// **验证需求：10.1**
///
/// 验证仅提供 nice 值但不提供任何选择器时，错误处理与原生实现一致。
#[test]
fn test_adjustment_without_selector() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_adjustment_without_selector", &["+5"]);
}

/// 测试无效的 PID 格式（非数字）
///
/// **验证需求：10.2**
///
/// 验证提供非数字的 PID 时，错误处理与原生实现一致。
#[test]
fn test_invalid_pid_format() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_invalid_pid_format", &["+5", "-p", "not_a_number"]);
}

/// 测试负数 PID
///
/// **验证需求：10.2**
///
/// 验证提供负数 PID 时，错误处理与原生实现一致。
#[test]
fn test_negative_pid() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_negative_pid", &["+5", "-p", "-1"]);
}

/// 测试 PID 为零
///
/// **验证需求：10.2**
///
/// 验证提供 PID 为 0 时，错误处理与原生实现一致。
#[test]
fn test_zero_pid() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_zero_pid", &["+5", "-p", "0"]);
}
