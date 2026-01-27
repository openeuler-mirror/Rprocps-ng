//! snice 详细输出选项兼容性测试
//!
//! 本测试文件验证 snice 工具的详细输出选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-v` 短格式详细输出选项
//! - `--verbose` 长格式详细输出选项
//! - 详细输出与其他选项的组合
//!
//! ## 接口选择
//!
//! 对于会修改系统状态的测试，使用 `compare_exit_code` 接口只比较退出码。
//! 对于不修改系统状态的测试（如 no-action 模式），使用 `compare_stdout` 接口。
//!
//! ## 测试安全性
//!
//! - 使用 `std::env::var("USER")` 获取当前用户
//! - 仅针对当前用户的进程进行测试
//!
//! ## 验证需求
//!
//! - 需求 7.1: `-v` 选项测试
//! - 需求 7.2: `--verbose` 选项测试
//! - 需求 7.3: 详细输出与其他选项组合测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试用户选择器。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 测试 `-v` 短格式详细输出选项
///
/// **验证需求：7.1**
///
/// 验证使用 `-v` 选项时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_short_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_short_option", &["+5", "-v", "-u", &user]);
}

/// 测试 `--verbose` 长格式详细输出选项
///
/// **验证需求：7.2**
///
/// 验证使用 `--verbose` 选项时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_long_option() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_verbose_long_option",
        &["+5", "--verbose", "-u", &user],
    );
}

/// 测试详细输出与用户选择器组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与 `-u` 选项组合使用时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_with_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_with_user", &["+5", "-v", "-u", &user]);
}

/// 测试详细输出与 nice 值调整组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与不同 nice 值组合使用时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_with_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_with_adjustment", &["-10", "-v", "-u", &user]);
}

/// 测试详细输出与 `-n`（--no-action）选项组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与 `-n` 选项组合使用时，退出码与原生实现一致。
/// 虽然 no-action 模式不会修改系统状态，但进程列表仍然是动态的，因此只比较退出码。
#[test]
fn test_verbose_with_no_action() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_verbose_with_no_action",
        &["+5", "-v", "-n", "-u", &user],
    );
}

/// 测试详细输出在参数列表不同位置
///
/// **验证需求：7.1**
///
/// 验证 `-v` 选项在参数列表不同位置时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_position_before() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_position_before", &["-v", "+5", "-u", &user]);
}

/// 测试详细输出在参数列表末尾
///
/// **验证需求：7.1**
///
/// 验证 `-v` 选项在参数列表末尾时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_position_end() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_position_end", &["+5", "-u", &user, "-v"]);
}

/// 测试详细输出与不存在的用户组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与不存在的用户组合时，错误处理与原生实现一致。
#[test]
fn test_verbose_with_nonexistent_user() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_verbose_with_nonexistent_user",
        &["+5", "-v", "-u", "nonexistent_user_xyz_12345"],
    );
}

/// 测试详细输出与边界 nice 值组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与最小边界 nice 值（-20）组合时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_with_min_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_verbose_with_min_adjustment",
        &["-20", "-v", "-u", &user],
    );
}

/// 测试详细输出与最大边界 nice 值组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与最大边界 nice 值（19）组合时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_with_max_adjustment() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_verbose_with_max_adjustment",
        &["+19", "-v", "-u", &user],
    );
}

/// 测试多次使用详细输出选项
///
/// **验证需求：7.1**
///
/// 验证多次使用 `-v` 选项时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_multiple() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_multiple", &["+5", "-v", "-v", "-u", &user]);
}

/// 测试详细输出与位置参数用户组合
///
/// **验证需求：7.3**
///
/// 验证 `-v` 与位置参数指定用户组合时，退出码与原生实现一致。
/// 由于 snice 会修改系统状态，详细输出会因测试顺序而变化，因此只比较退出码。
#[test]
fn test_verbose_with_positional_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code("test_verbose_with_positional_user", &["+5", "-v", &user]);
}
