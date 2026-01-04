//! pmap -x/--extended 选项兼容性测试
//!
//! 测试扩展格式输出。

use compat_test::Comparator;
use std::process;

#[test]
fn test_extended_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_extended_short", &["-x", &pid]);
}

#[test]
fn test_extended_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_extended_long", &["--extended", &pid]);
}
