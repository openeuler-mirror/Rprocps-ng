//! pidof -q 选项兼容性测试
//!
//! 验证静默模式选项与系统原生 pidof 一致。
//! -q 选项仅设置退出码而不输出任何内容。
//!
//! _Requirements: 5.1, 5.2_

use compat_test::Comparator;

/// 测试 -q 选项查找存在的进程
#[test]
fn test_quiet_existing() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_quiet_existing", &["-q", "bash"]);
}

/// 测试 -q 选项查找不存在的进程
#[test]
fn test_quiet_nonexistent() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header(
        "test_quiet_nonexistent",
        &["-q", "nonexistent_process_name_xyz"],
    );
}
