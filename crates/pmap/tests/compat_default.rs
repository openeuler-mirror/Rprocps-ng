//! pmap 默认输出兼容性测试
//!
//! 测试 pmap 对当前进程的默认输出格式。

use compat_test::Comparator;
use std::process;

#[test]
fn test_default_output() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_default_output", &[&pid]);
}

#[test]
fn test_multiple_pids() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_multiple_pids", &[&pid, &pid]);
}
