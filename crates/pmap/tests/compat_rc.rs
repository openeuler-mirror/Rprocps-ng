//! pmap RC 文件相关选项兼容性测试
//!
//! 测试 -c/--read-rc、-C/--read-rc-from、-n/--create-rc、-N/--create-rc-to 选项。

use compat_test::Comparator;
use std::process;

#[test]
fn test_read_rc_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_read_rc_short", &["-c", &pid]);
}

#[test]
fn test_read_rc_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_read_rc_long", &["--read-rc", &pid]);
}

#[test]
fn test_create_rc_short() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_create_rc_short", &["-n"]);
}

#[test]
fn test_create_rc_long() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_create_rc_long", &["--create-rc"]);
}
