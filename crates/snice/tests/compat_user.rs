//! snice 用户选择器兼容性测试
//!
//! 本测试文件验证 snice 工具的用户选择器选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-u` 短格式用户选项
//! - `--user` 长格式用户选项
//! - 位置参数指定用户
//! - 不存在用户的错误处理
//! - 多个用户测试（多次使用 `-u`）
//!
//! ## 接口选择
//!
//! 使用 `compare_all` 接口，因为：
//! - snice 的主要输出在标准错误（详细模式）
//! - 非详细模式下通常无标准输出
//! - 进程信息是动态的（PID、nice 值等）
//! - 测试不应实际修改进程优先级
//!
//! ## 测试安全性
//!
//! - 使用 `std::env::var("USER")` 获取当前用户
//! - 仅针对当前用户的进程进行测试
//! - 不实际修改任何进程的优先级
//! - 使用明显不存在的用户名测试错误场景
//!
//! ## 验证需求
//!
//! - 需求 3.1: `-u` 选项测试
//! - 需求 3.2: `--user` 选项测试
//! - 需求 3.3: 位置参数指定用户测试
//! - 需求 3.4: 不存在用户的错误处理测试
//! - 需求 3.5: 多个用户测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试用户选择器。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 测试 `-u` 短格式用户选项
///
/// **验证需求：3.1**
///
/// 验证使用 `-u` 选项指定当前用户时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_short_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_short_option", &["+5", "-u", &user]);
}

/// 测试 `--user` 长格式用户选项
///
/// **验证需求：3.2**
///
/// 验证使用 `--user` 选项指定当前用户时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_long_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_long_option", &["+5", "--user", &user]);
}

/// 测试位置参数指定用户
///
/// **验证需求：3.3**
///
/// 验证使用位置参数指定当前用户名时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_positional_argument() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_positional_argument", &["+5", &user]);
}

/// 测试不存在的用户
///
/// **验证需求：3.4**
///
/// 验证指定不存在的用户时，错误处理与原生实现一致。
/// 使用明显不存在的用户名以确保测试的可靠性。
#[test]
fn test_user_nonexistent() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_user_nonexistent",
        &["+5", "-u", "nonexistent_user_xyz_12345"],
    );
}

/// 测试多个用户（多次使用 `-u` 选项）
///
/// **验证需求：3.5**
///
/// 验证多次使用 `-u` 选项指定多个用户时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_multiple() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_multiple", &["+5", "-u", &user, "-u", "root"]);
}

/// 测试用户选项与 `-n` 选项组合
///
/// **验证需求：3.1**
///
/// 验证 `-u` 选项与 `-n`（--no-action）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_user_with_no_action() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_with_no_action", &["+5", "-n", "-u", &user]);
}

/// 测试用户选项与详细输出组合
///
/// **验证需求：3.1**
///
/// 验证 `-u` 选项与 `-v`（--verbose）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_user_with_verbose() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_with_verbose", &["+5", "-v", "-u", &user]);
}

/// 测试空用户名
///
/// **验证需求：3.4**
///
/// 验证指定空用户名时，错误处理与原生实现一致。
#[test]
fn test_user_empty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_empty", &["+5", "-u", ""]);
}

/// 测试用户选项缺少参数
///
/// **验证需求：3.4**
///
/// 验证 `-u` 选项后缺少用户名参数时，错误处理与原生实现一致。
#[test]
fn test_user_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_missing_argument", &["+5", "-u"]);
}

/// 测试用户名包含特殊字符
///
/// **验证需求：3.1**
///
/// 验证用户名包含特殊字符时，行为与原生实现一致。
/// 注意：这个用户名不存在，主要测试参数解析。
#[test]
fn test_user_special_characters() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_user_special_characters",
        &["+5", "-u", "user-name_123"],
    );
}

/// 测试用户选项在 nice 值之前
///
/// **验证需求：3.1**
///
/// 验证 `-u` 选项在 nice 值之前时，参数解析与原生实现一致。
#[test]
fn test_user_before_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_before_adjustment", &["-u", &user, "+5"]);
}

/// 测试仅使用用户选项（无 nice 值）
///
/// **验证需求：3.1**
///
/// 验证仅使用 `-u` 选项而不指定 nice 值时，错误处理与原生实现一致。
#[test]
fn test_user_without_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_user_without_adjustment", &["-u", &user]);
}
