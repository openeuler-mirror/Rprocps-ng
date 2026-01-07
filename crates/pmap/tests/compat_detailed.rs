//! pmap -X 选项兼容性测试
//!
//! 测试详细格式输出（基于 /proc/PID/smaps）。

use compat_test::Comparator;
use std::process;

#[test]
fn test_detailed() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_detailed", &["-X", &pid]);
}
