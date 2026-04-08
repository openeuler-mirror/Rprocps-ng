//! pidof -h/--help 选项兼容性测试
//!
//! 验证帮助信息输出与系统原生 pidof 一致。
//!
//! _Requirements: 1.1, 1.2_

use compat_test::Comparator;

/// 测试 -h 短选项
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_help_short", &["-h"]);
}

/// 测试 --help 长选项
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_help_long", &["--help"]);
}
