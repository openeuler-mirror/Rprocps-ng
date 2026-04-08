//! kill -s/--signal 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_signal_name_term() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_name_term", &["-s", "TERM"]);
}

#[test]
fn test_signal_long_option_kill() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_long_option_kill", &["--signal", "KILL"]);
}

#[test]
fn test_signal_number() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_number", &["-s", "15"]);
}

#[test]
fn test_signal_rtmin_number() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_rtmin_number", &["-s", "34"]);
}

#[test]
fn test_signal_rtmin_offset() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_rtmin_offset", &["-s", "RTMIN+5"]);
}
