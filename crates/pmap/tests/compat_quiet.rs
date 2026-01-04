//! pmap -q/--quiet 选项兼容性测试
//!
//! 测试安静模式（不显示头部和尾部）。

use compat_test::Comparator;
use std::process;

#[test]
fn test_quiet_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_quiet_short", &["-q", &pid]);
}

#[test]
fn test_quiet_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_quiet_long", &["--quiet", &pid]);
}

#[test]
fn test_quiet_with_extended() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_quiet_with_extended", &["-q", "-x", &pid]);
}

#[test]
fn test_quiet_with_device() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_quiet_with_device", &["-q", "-d", &pid]);
}
