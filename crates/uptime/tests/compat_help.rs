//! uptime 帮助信息兼容性测试

use compat_test::Comparator;

#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("uptime");
    // 帮助信息只比较表头和退出码，因为详细内容（如程序名）可能不同
    comparator.compare_header("test_help_short", &["-h"]);
}

#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_help_long", &["--help"]);
}
