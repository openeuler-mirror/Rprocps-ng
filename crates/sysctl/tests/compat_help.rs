//! sysctl 帮助和版本信息兼容性测试

use compat_test::Comparator;

/// 测试 --help 选项
///
/// 验证 --help 选项的输出格式与系统 sysctl 一致
#[test]
#[ignore]
fn test_help_long() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all("test_help_long", &["--help"]);
}

/// 测试 -h 选项
///
/// 验证 -h 选项的输出格式与系统 sysctl 一致
#[test]
#[ignore]
fn test_help_short() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all("test_help_short", &["-h"]);
}

/// 测试 -d 选项（帮助别名）
///
/// 验证 -d 选项作为帮助别名的行为与系统 sysctl 一致
#[test]
#[ignore]
fn test_help_alias_d() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all("test_help_alias_d", &["-d"]);
}

/// 测试 --version 选项
///
/// 验证 --version 选项的输出格式与系统 sysctl 一致
/// 注意：版本号可能不同，此测试可能失败
#[test]
#[ignore]
fn test_version_long() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all("test_version_long", &["--version"]);
}

/// 测试 -V 选项
///
/// 验证 -V 选项的输出格式与系统 sysctl 一致
/// 注意：版本号可能不同，此测试可能失败
#[test]
#[ignore]
fn test_version_short() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all("test_version_short", &["-V"]);
}
