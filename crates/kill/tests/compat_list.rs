//! kill -l/--list 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_list_short() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_short", &["-l"]);
}

#[test]
fn test_list_long() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_long", &["--list"]);
}

#[test]
fn test_list_signal_number() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_signal_number", &["-l", "15"]);
}

#[test]
fn test_list_signal_name() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_signal_name", &["-l", "TERM"]);
}

#[test]
fn test_list_signal_name_with_prefix() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_signal_name_with_prefix", &["-l", "SIGTERM"]);
}
