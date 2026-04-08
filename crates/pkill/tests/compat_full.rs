//! pkill 完整命令行匹配选项 -f/--full 兼容性测试
//!
//! 测试 -f 和 --full 选项，匹配完整命令行而非仅进程名
//! 配合 -c 计数模式和不存在的进程名确保安全
//!
//! 安全注意：所有测试只使用不存在的进程名模式，避免匹配到真实进程
//!
//! _Requirements: 4.1, 4.2_

use compat_test::Comparator;

/// 测试 -f 短选项（匹配不存在的进程）
#[test]
fn test_full_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_full_short_no_match", &["-f", "-c", "xyznoexist"]);
}

/// 测试 --full 长选项（匹配不存在的进程）
#[test]
fn test_full_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_full_long_no_match", &["--full", "-c", "xyznoexist"]);
}

/// 测试 -f 匹配命令行参数模式（使用不存在的路径）
#[test]
fn test_full_short_match_args() {
    let mut comparator = Comparator::new("pkill");
    // 使用不存在的路径模式，确保不会匹配到真实进程
    comparator.compare_header(
        "test_full_short_match_args",
        &["-f", "-c", "/nonexistent/path/xyznoexist"],
    );
}

/// 测试 --full 匹配命令行参数模式（使用不存在的路径）
#[test]
fn test_full_long_match_args() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_full_long_match_args",
        &["--full", "-c", "/nonexistent/path/xyznoexist"],
    );
}

/// 测试 -f 配合正则表达式（使用不存在的模式）
#[test]
fn test_full_with_regex() {
    let mut comparator = Comparator::new("pkill");
    // 使用不可能匹配的正则表达式模式
    comparator.compare_header(
        "test_full_with_regex",
        &["-f", "-c", "^xyznoexist_regex_pattern$"],
    );
}

/// 测试 --full 配合信号选项
#[test]
fn test_full_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_full_with_signal",
        &["--full", "-c", "--signal", "0", "xyznoexist"],
    );
}

/// 测试 -f 匹配包含特殊字符的模式
#[test]
fn test_full_match_special_pattern() {
    let mut comparator = Comparator::new("pkill");
    // 使用不存在的特殊模式
    comparator.compare_header(
        "test_full_match_special_pattern",
        &["-f", "-c", "xyznoexist.*argument"],
    );
}
