//! kill -p/--pid 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_pid_short_option() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_pid_short_option", &["-p", &pid]);
}

#[test]
fn test_pid_long_option() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_pid_long_option", &["--pid", &pid]);
}

#[test]
fn test_pid_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_pid_multiple_pids", &["-p", &pid, "1"]);
}
