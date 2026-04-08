//! kill --verbose 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_verbose_with_pid_option() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_verbose_with_pid_option", &["--verbose", "-p", &pid]);
}

#[test]
fn test_verbose_with_signal_zero() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header(
        "test_verbose_with_signal_zero",
        &["--verbose", "-s", "0", &pid],
    );
}

#[test]
fn test_verbose_with_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header(
        "test_verbose_with_multiple_pids",
        &["--verbose", "-p", &pid, "1"],
    );
}
