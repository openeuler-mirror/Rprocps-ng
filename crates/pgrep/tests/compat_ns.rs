//! pgrep --ns 选项兼容性测试
//!
//! 测试 --ns 选项
//! --ns 选项匹配与指定 PID 属于同一命名空间的进程
//!
//! 注意：进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 12_

use compat_test::Comparator;

/// 测试 --ns 选项（使用 PID 1）
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_ns() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_ns", &["--ns", "1", "."]);
}
