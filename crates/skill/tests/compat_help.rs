//! skill -h/--help 选项兼容性测试
//!
//! 验证帮助信息输出与系统原生 skill 一致。
//!
//! _Requirements: 2.1, 2.2_

use compat_test::Comparator;

/// 测试 -h 短选项
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_all("test_help_short", &["-h"]);
}

/// 测试 --help 长选项
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_all("test_help_long", &["--help"]);
}
