//! kill 组合选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_list_table_conflict() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_list_table_conflict", &["-l", "-L"]);
}

#[test]
fn test_signal_pid_only() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_signal_pid_only", &["-s", "TERM", "-p", &pid]);
}

#[test]
fn test_verbose_signal() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_verbose_signal", &["--verbose", "-s", "0", &pid]);
}

#[test]
fn test_all_signal() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_all_signal", &["-a", "-s", "TERM"]);
}
