//! pkill 精确匹配选项 -x/--exact 兼容性测试
//!
//! 测试 -x 和 --exact 选项，精确匹配进程名（而非子串匹配）
//! 配合 -c 计数模式或不存在的进程名确保安全
//!
//! _Requirements: 4.3, 4.4_

use compat_test::Comparator;

/// 测试 -x 短选项（匹配不存在的进程）
#[test]
fn test_exact_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_exact_short_no_match", &["-x", "-c", "xyznoexist"]);
}

/// 测试 --exact 长选项（匹配不存在的进程）
#[test]
fn test_exact_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_exact_long_no_match", &["--exact", "-c", "xyznoexist"]);
}

/// 测试 -x 精确匹配存在的进程
#[test]
fn test_exact_short_match() {
    let mut comparator = Comparator::new("pkill");
    // 精确匹配 bash 进程名
    comparator.compare_header("test_exact_short_match", &["-x", "-c", "bash"]);
}

/// 测试 --exact 精确匹配存在的进程
#[test]
fn test_exact_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_exact_long_match", &["--exact", "-c", "bash"]);
}

/// 测试 -x 不匹配子串
#[test]
fn test_exact_no_substring_match() {
    let mut comparator = Comparator::new("pkill");
    // "bas" 不应该匹配 "bash"（精确匹配模式）
    comparator.compare_header("test_exact_no_substring_match", &["-x", "-c", "bas"]);
}

/// 测试 --exact 不匹配子串
#[test]
fn test_exact_long_no_substring_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_exact_long_no_substring_match",
        &["--exact", "-c", "bas"],
    );
}

/// 测试 -x 配合信号选项
#[test]
fn test_exact_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_exact_with_signal",
        &["-x", "-c", "--signal", "0", "xyznoexist"],
    );
}

/// 测试 -x 配合 -e 显示选项
#[test]
fn test_exact_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_exact_with_echo", &["-x", "-e", "-c", "xyznoexist"]);
}
