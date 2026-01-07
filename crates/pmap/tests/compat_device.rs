//! pmap -d/--device 选项兼容性测试
//!
//! 测试设备格式输出。

use compat_test::Comparator;
use std::process;

#[test]
fn test_device_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_device_short", &["-d", &pid]);
}

#[test]
fn test_device_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_device_long", &["--device", &pid]);
}
