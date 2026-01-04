//! pmap -p/--show-path 选项兼容性测试
//!
//! 测试显示完整路径。

use compat_test::Comparator;
use std::process;

#[test]
fn test_show_path_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_show_path_short", &["-p", &pid]);
}

#[test]
fn test_show_path_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stdout("test_show_path_long", &["--show-path", &pid]);
}
