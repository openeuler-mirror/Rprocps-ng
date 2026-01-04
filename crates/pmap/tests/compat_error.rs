//! pmap 错误处理兼容性测试
//!
//! 测试各种错误情况的处理。

use compat_test::Comparator;

#[test]
fn test_no_pid() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_no_pid", &[]);
}

#[test]
fn test_invalid_pid() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_invalid_pid", &["99999999"]);
}

#[test]
fn test_negative_pid() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_negative_pid", &["-1"]);
}

#[test]
fn test_non_numeric_pid() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_non_numeric_pid", &["abc"]);
}

#[test]
fn test_missing_range_value() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_missing_range_value", &["-A"]);
}

#[test]
fn test_missing_rc_file() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_missing_rc_file", &["-C"]);
}

#[test]
fn test_missing_create_rc_file() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_missing_create_rc_file", &["-N"]);
}
