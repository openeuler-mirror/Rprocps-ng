//! pmap -A/--range 选项兼容性测试
//!
//! 测试地址范围过滤功能。

use compat_test::Comparator;
use std::process;

#[test]
fn test_range_short_single() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_range_short_single", &["-A", "0x400000", &pid]);
}

#[test]
fn test_range_short_pair() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout(
        "test_range_short_pair",
        &["-A", "0x400000,0x7fffffffffff", &pid],
    );
}

#[test]
fn test_range_long_single() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_range_long_single", &["--range=0x400000", &pid]);
}

#[test]
fn test_range_long_pair() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout(
        "test_range_long_pair",
        &["--range=0x400000,0x7fffffffffff", &pid],
    );
}

#[test]
fn test_range_decimal() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_range_decimal", &["-A", "4194304", &pid]);
}
