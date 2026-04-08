//! slabtop -h/--help 选项兼容性测试
//!
//! 验证 -h 和 --help 选项输出与原生工具一致

use compat_test::Comparator;

/// 测试 -h 短选项的帮助信息输出
///
/// 验证使用 -h 选项时，输出的帮助信息、退出码与原生 slabtop 完全一致
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_help_short", &["-h"]);
}

/// 测试 --help 长选项的帮助信息输出
///
/// 验证使用 --help 选项时，输出的帮助信息、退出码与原生 slabtop 完全一致
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_help_long", &["--help"]);
}
