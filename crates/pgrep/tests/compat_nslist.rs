//! pgrep --nslist 选项兼容性测试
//!
//! 测试 --nslist 选项
//! --nslist 选项指定要检查的命名空间类型列表
//!
//! 注意：进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 12_

use compat_test::Comparator;

/// 测试 --nslist 选项（与 --ns 组合使用）
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_nslist() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_nslist", &["--ns", "1", "--nslist", "net,pid", "."]);
}
