//! pidof -w/--with-workers 选项兼容性测试
//!
//! 验证内核工作线程选项与系统原生 pidof 一致。
//! -w 选项包含内核工作线程（kworker）在结果中。
//!
//! _Requirements: 6.1, 6.2_

use compat_test::Comparator;

/// 测试 -w 短选项
#[test]
fn test_workers_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_workers_short", &["-w", "kworker"]);
}

/// 测试 --with-workers 长选项
#[test]
fn test_workers_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_workers_long", &["--with-workers", "kworker"]);
}
