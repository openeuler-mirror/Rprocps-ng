//! pkill 大小写不敏感匹配选项 -i/--ignore-case 兼容性测试
//!
//! 测试 -i 和 --ignore-case 选项，大小写不敏感匹配进程名
//! 配合 -c 计数模式或不存在的进程名确保安全
//!
//! _Requirements: 4.5, 4.6_

use compat_test::Comparator;

/// 测试 -i 短选项（匹配不存在的进程）
#[test]
fn test_ignore_case_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_short_no_match",
        &["-i", "-c", "XYZNOEXIST"],
    );
}

/// 测试 --ignore-case 长选项（匹配不存在的进程）
#[test]
fn test_ignore_case_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_long_no_match",
        &["--ignore-case", "-c", "XYZNOEXIST"],
    );
}

/// 测试 -i 大写匹配小写进程名
#[test]
fn test_ignore_case_upper_match_lower() {
    let mut comparator = Comparator::new("pkill");
    // 使用大写 BASH 匹配小写 bash
    comparator.compare_header("test_ignore_case_upper_match_lower", &["-i", "-c", "BASH"]);
}

/// 测试 --ignore-case 大写匹配小写进程名
#[test]
fn test_ignore_case_long_upper_match_lower() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_long_upper_match_lower",
        &["--ignore-case", "-c", "BASH"],
    );
}

/// 测试 -i 混合大小写匹配
#[test]
fn test_ignore_case_mixed() {
    let mut comparator = Comparator::new("pkill");
    // 使用混合大小写 BaSh 匹配 bash
    comparator.compare_header("test_ignore_case_mixed", &["-i", "-c", "BaSh"]);
}

/// 测试 --ignore-case 混合大小写匹配
#[test]
fn test_ignore_case_long_mixed() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_long_mixed",
        &["--ignore-case", "-c", "BaSh"],
    );
}

/// 测试 -i 配合信号选项
#[test]
fn test_ignore_case_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_with_signal",
        &["-i", "-c", "--signal", "0", "XYZNOEXIST"],
    );
}

/// 测试 -i 配合 -e 显示选项
#[test]
fn test_ignore_case_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_case_with_echo",
        &["-i", "-e", "-c", "XYZNOEXIST"],
    );
}

/// 测试 -i 配合正则表达式
#[test]
fn test_ignore_case_with_regex() {
    let mut comparator = Comparator::new("pkill");
    // 使用大写正则表达式匹配
    comparator.compare_header("test_ignore_case_with_regex", &["-i", "-c", "^BASH$"]);
}
