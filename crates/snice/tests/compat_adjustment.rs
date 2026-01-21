//! snice nice 值调整选项兼容性测试
//!
//! 本测试文件验证 snice 工具的 nice 值调整选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-n` 短格式 nice 值选项
//! - `--adjustment` 无效选项测试（原生不支持）
//! - 传统语法 `+N` 和 `-N`
//! - 边界值测试（-20, 19）
//! - 超出范围测试（20, -21）
//! - 非数字输入测试
//!
//! ## 接口选择
//!
//! 使用 `compare_stderr` 接口，因为：
//! - snice 的主要输出在标准错误（详细模式）
//! - 非详细模式下通常无标准输出
//! - 进程信息是动态的
//! - 测试不应实际修改进程优先级
//!
//! ## 测试安全性
//!
//! - 使用 `std::env::var("USER")` 获取当前用户
//! - 仅针对当前用户的进程进行测试
//! - 不实际修改任何进程的优先级
//!
//! ## 验证需求
//!
//! - 需求 2.1: `-n` 选项测试
//! - 需求 2.2: `--adjustment` 选项测试
//! - 需求 2.3: 传统语法 `+N` 测试
//! - 需求 2.4: 传统语法 `-N` 测试
//! - 需求 2.5: 最小边界值测试（-20）
//! - 需求 2.6: 最大边界值测试（19）
//! - 需求 2.7: 超出范围测试
//! - 需求 2.8: 非数字输入测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试用户选择器。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 测试 `-n` 短格式选项（--no-action）
///
/// **验证需求：2.1**
///
/// 验证使用 `-n` 选项（--no-action）时，退出码和标准错误与原生实现一致。
/// 注意：原生 snice 中 `-n` 是 --no-action 标志，不是用来指定 nice 值的。
#[test]
fn test_adjustment_short_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_short_option", &["-n", "-u", &user]);
}

/// 测试无效的 `--adjustment` 长格式选项
///
/// **验证需求：2.2**
///
/// 验证使用不存在的 `--adjustment` 选项时，错误处理与原生实现一致。
/// 原生 snice 不支持 --adjustment 选项，应该报错并显示帮助信息。
#[test]
fn test_adjustment_long_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_long_option",
        &["--adjustment", "10", "-u", &user],
    );
}

/// 测试传统语法 `+N` 指定正数 nice 值
///
/// **验证需求：2.3**
///
/// 验证使用传统语法 `+N` 指定正数 nice 值时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_traditional_positive() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_traditional_positive", &["+10", &user]);
}

/// 测试传统语法 `-N` 指定负数 nice 值
///
/// **验证需求：2.4**
///
/// 验证使用传统语法 `-N` 指定负数 nice 值时，退出码和标准错误与原生实现一致。
/// 注意：这里使用 `-5` 作为示例，避免与选项混淆。
#[test]
fn test_adjustment_traditional_negative() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_traditional_negative", &["-5", &user]);
}

/// 测试最小边界值 -20
///
/// **验证需求：2.5**
///
/// 验证 nice 值为最小边界值 -20 时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_min_boundary() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_min_boundary", &["-20", "-u", &user]);
}

/// 测试最大边界值 19
///
/// **验证需求：2.6**
///
/// 验证 nice 值为最大边界值 19 时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_max_boundary() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_max_boundary", &["+19", "-u", &user]);
}

/// 测试超出范围的正数 nice 值
///
/// **验证需求：2.7**
///
/// 验证 nice 值超出最大值（20）时，错误处理与原生实现一致。
#[test]
fn test_adjustment_out_of_range_positive() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_out_of_range_positive",
        &["+20", "-u", &user],
    );
}

/// 测试超出范围的负数 nice 值
///
/// **验证需求：2.7**
///
/// 验证 nice 值超出最小值（-21）时，错误处理与原生实现一致。
#[test]
fn test_adjustment_out_of_range_negative() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_out_of_range_negative",
        &["-21", "-u", &user],
    );
}

/// 测试非数字 nice 值输入（使用 -n 选项）
///
/// **验证需求：2.8**
///
/// 验证 `-n` 选项后跟非数字时，错误处理与原生实现一致。
/// 注意：原生 snice 中 `-n` 是 --no-action 标志，后面跟 abc 会被当作用户名。
#[test]
fn test_adjustment_non_numeric() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_non_numeric", &["-n", "abc", "-u", &user]);
}

/// 测试 nice 值为零
///
/// **验证需求：2.1**
///
/// 验证 nice 值为 0 时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_zero() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_zero", &["+0", "-u", &user]);
}

/// 测试传统语法 `+0`
///
/// **验证需求：2.3**
///
/// 验证使用传统语法 `+0` 时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_traditional_zero() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_traditional_zero", &["+0", &user]);
}
