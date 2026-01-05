//! pmap -XX 选项兼容性测试
//!
//! 测试显示内核提供的所有信息。

use compat_test::Comparator;
use std::process;

#[test]
fn test_everything() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_everything", &["-XX", &pid]);
}
