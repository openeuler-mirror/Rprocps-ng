//! pwdx 帮助信息兼容性测试
//!
//! 本测试模块验证 pwdx 工具的帮助信息输出与原生 procps-ng pwdx 工具的兼容性。
//! 使用 compare_header 接口比较完整的帮助信息输出。

use compat_test::Comparator;

/// 测试 -h 选项的帮助信息输出
///
/// 验证短选项 -h 的帮助信息与原生实现一致
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_help_short", &["-h"]);
}

/// 测试 --help 选项的帮助信息输出
///
/// 验证长选项 --help 的帮助信息与原生实现一致
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_help_long", &["--help"]);
}
