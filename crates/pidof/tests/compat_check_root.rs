//! pidof -c/--check-root 选项兼容性测试
//!
//! 验证根目录检查选项与系统原生 pidof 一致。
//! -c 选项仅返回与当前进程具有相同根目录的进程。
//!
//! _Requirements: 4.1, 4.2_

use compat_test::Comparator;

/// 测试 -c 短选项
#[test]
fn test_check_root_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_check_root_short", &["-c", "bash"]);
}

/// 测试 --check-root 长选项
#[test]
fn test_check_root_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_check_root_long", &["--check-root", "bash"]);
}
