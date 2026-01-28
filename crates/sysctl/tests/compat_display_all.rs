//! sysctl 显示所有参数选项兼容性测试
//!
//! 测试 -a/--all、-A 和 -X 选项的行为与系统 sysctl 的兼容性。
//! 这些选项用于显示所有可用的内核参数。

use compat_test::Comparator;

/// 测试 -a 选项（显示所有参数）
///
/// 验证 -a 选项能够显示所有可用的内核参数，
/// 输出格式与系统 sysctl 一致。
#[test]
fn test_display_all_short() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_short", &["-a"]);
}

/// 测试 --all 选项（显示所有参数）
///
/// 验证 --all 选项能够显示所有可用的内核参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_long() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_long", &["--all"]);
}

/// 测试 -A 选项（-a 的别名）
///
/// 验证 -A 选项作为 -a 的别名，能够显示所有可用的内核参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_alias_a() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_alias_a", &["-A"]);
}

/// 测试 -X 选项（-a 的别名）
///
/// 验证 -X 选项作为 -a 的别名，能够显示所有可用的内核参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_alias_x() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_alias_x", &["-X"]);
}

/// 测试 -a 和 -A 选项的输出一致性
///
/// 验证 -a 和 -A 选项产生相同的输出结果。
#[test]
#[ignore]
fn test_display_all_consistency_a_vs_alias_a() {
    let mut comparator = Comparator::new("sysctl");

    // 分别测试 -a 和 -A
    comparator.compare_all_ignore_dynamic("test_display_all_consistency_a", &["-a"]);
    comparator.compare_all_ignore_dynamic("test_display_all_consistency_alias_a", &["-A"]);
}

/// 测试 -a 和 -X 选项的输出一致性
///
/// 验证 -a 和 -X 选项产生相同的输出结果。
#[test]
#[ignore]
fn test_display_all_consistency_a_vs_alias_x() {
    let mut comparator = Comparator::new("sysctl");

    // 分别测试 -a 和 -X
    comparator.compare_all_ignore_dynamic("test_display_all_consistency_a", &["-a"]);
    comparator.compare_all_ignore_dynamic("test_display_all_consistency_alias_x", &["-X"]);
}

/// 测试 -a 选项与 --deprecated 组合
///
/// 验证 -a --deprecated 选项组合能够显示包括已弃用参数在内的所有参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_with_deprecated() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_with_deprecated", &["-a", "--deprecated"]);
}

/// 测试 -A 选项与 --deprecated 组合
///
/// 验证 -A --deprecated 选项组合能够显示包括已弃用参数在内的所有参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_alias_a_with_deprecated() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic(
        "test_display_all_alias_a_with_deprecated",
        &["-A", "--deprecated"],
    );
}

/// 测试 -X 选项与 --deprecated 组合
///
/// 验证 -X --deprecated 选项组合能够显示包括已弃用参数在内的所有参数，
/// 输出格式与系统 sysctl 一致。
#[test]
#[ignore]
fn test_display_all_alias_x_with_deprecated() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic(
        "test_display_all_alias_x_with_deprecated",
        &["-X", "--deprecated"],
    );
}

/// 测试 -a 选项的输出包含常见参数
///
/// 验证 -a 选项的输出包含一些常见的内核参数，
/// 确保基本功能正常工作。
#[test]
#[ignore]
fn test_display_all_contains_common_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic("test_display_all_contains_common_params", &["-a"]);
}
