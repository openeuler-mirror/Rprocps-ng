//! snice 交互模式选项兼容性测试
//!
//! 本测试文件验证 snice 工具的交互模式选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-i` 短格式交互模式选项
//! - `--interactive` 长格式交互模式选项
//!
//! ## 接口选择
//!
//! 使用 `compare_all` 接口比较退出码和标准错误。
//! 交互模式在没有输入的情况下会立即退出，不会实际修改进程优先级。
//!
//! ## 测试安全性
//!
//! - 使用 `std::env::var("USER")` 获取当前用户
//! - 仅针对当前用户的进程进行测试
//! - 交互模式在测试环境中无输入时会立即退出
//!
//! ## 验证需求
//!
//! - 需求 8.1: `-i` 选项测试
//! - 需求 8.2: `--interactive` 选项测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试用户选择器。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 测试 `-i` 短格式交互模式选项
///
/// **验证需求：8.1**
///
/// 验证使用 `-i` 选项时，退出码和标准错误与原生实现一致。
/// 交互模式在没有输入的情况下会立即退出。
#[test]
fn test_interactive_short_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_short_option", &["+5", "-i", "-u", &user]);
}

/// 测试 `--interactive` 长格式交互模式选项
///
/// **验证需求：8.2**
///
/// 验证使用 `--interactive` 选项时，退出码和标准错误与原生实现一致。
/// 交互模式在没有输入的情况下会立即退出。
#[test]
fn test_interactive_long_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_long_option",
        &["+5", "--interactive", "-u", &user],
    );
}

/// 测试交互模式与用户选择器组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与 `-u` 选项组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_with_user", &["+5", "-i", "-u", &user]);
}

/// 测试交互模式与详细输出组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与 `-v` 选项组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_verbose() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_interactive_with_verbose",
        &["+5", "-i", "-v", "-u", &user],
    );
}

/// 测试交互模式与 nice 值调整组合
///
/// **验证需求：8.1**
///
/// 验证 `-i` 与不同 nice 值组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_with_adjustment",
        &["-10", "-i", "-u", &user],
    );
}

/// 测试交互模式在参数列表不同位置
///
/// **验证需求：8.1**
///
/// 验证 `-i` 选项在参数列表不同位置时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_position_before() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_position_before",
        &["-i", "+5", "-u", &user],
    );
}

/// 测试交互模式在参数列表末尾
///
/// **验证需求：8.1**
///
/// 验证 `-i` 选项在参数列表末尾时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_position_end() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_position_end", &["+5", "-u", &user, "-i"]);
}

/// 测试交互模式与不存在的用户组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与不存在的用户组合时，错误处理与原生实现一致。
#[test]
fn test_interactive_with_nonexistent_user() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_with_nonexistent_user",
        &["+5", "-i", "-u", "nonexistent_user_xyz_12345"],
    );
}

/// 测试交互模式与边界 nice 值组合
///
/// **验证需求：8.1**
///
/// 验证 `-i` 与最小边界 nice 值（-20）组合时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_min_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_with_min_adjustment",
        &["-20", "-i", "-u", &user],
    );
}

/// 测试交互模式与最大边界 nice 值组合
///
/// **验证需求：8.1**
///
/// 验证 `-i` 与最大边界 nice 值（19）组合时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_max_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_with_max_adjustment",
        &["+19", "-i", "-u", &user],
    );
}

/// 测试多次使用交互模式选项
///
/// **验证需求：8.1**
///
/// 验证多次使用 `-i` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_multiple() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_multiple",
        &["+5", "-i", "-i", "-u", &user],
    );
}

/// 测试交互模式与位置参数用户组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与位置参数指定用户组合时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_positional_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_interactive_with_positional_user",
        &["+5", "-i", &user],
    );
}

/// 测试交互模式与 PID 选择器组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与 `-p` 选项组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_with_pid", &["+5", "-i", "-p", &pid]);
}

/// 测试交互模式与终端选择器组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与 `-t` 选项组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_tty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_with_tty", &["+5", "-i", "-t", "pts/0"]);
}

/// 测试交互模式与命令选择器组合
///
/// **验证需求：8.2**
///
/// 验证 `-i` 与 `-c` 选项组合使用时，退出码和标准错误与原生实现一致。
#[test]
fn test_interactive_with_command() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_interactive_with_command", &["+5", "-i", "-c", "bash"]);
}
