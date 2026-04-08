//! pidof -t/--lightweight 选项兼容性测试
//!
//! 验证线程选项与系统原生 pidof 一致。
//! -t 选项包含线程（轻量级进程）在结果中。
//!
//! _Requirements: 9.1, 9.2_

use compat_test::Comparator;

/// 测试 -t 短选项
#[test]
fn test_lightweight_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_lightweight_short", &["-t", "bash"]);
}

/// 测试 --lightweight 长选项
#[test]
fn test_lightweight_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_lightweight_long", &["--lightweight", "bash"]);
}
