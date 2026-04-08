//! pgrep --signal 选项兼容性测试
//!
//! 测试 --signal 选项（信号名称和信号编号）
//!
//! _Requirements: 13_

use compat_test::Comparator;

// ============================================================================
// ============================================================================

/// 测试 --signal TERM 选项
#[test]
fn test_signal_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_signal_name", &["--signal", "TERM", "init"]);
}

// ============================================================================
// ============================================================================

/// 测试 --signal 15 选项
#[test]
fn test_signal_number() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_signal_number", &["--signal", "15", "init"]);
}
