//! kill 错误处理兼容性测试

use compat_test::Comparator;

#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_invalid_long_option", &["--invalid-option"]);
}

#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_invalid_short_option", &["-x"]);
}

#[test]
fn test_invalid_signal_name() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_invalid_signal_name", &["-s", "INVALID", "1234"]);
}

#[test]
fn test_invalid_signal_number() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_invalid_signal_number", &["-s", "999", "1234"]);
}

#[test]
fn test_invalid_pid_string() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_invalid_pid_string", &["abc"]);
}

#[test]
fn test_nonexistent_pid() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_nonexistent_pid", &["999999"]);
}

#[test]
fn test_missing_pid_argument() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_missing_pid_argument", &[]);
}

#[test]
fn test_missing_signal_argument() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_missing_signal_argument", &["-s"]);
}

#[test]
fn test_missing_queue_argument() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_missing_queue_argument", &["-q"]);
}
