//! kill 进程组信号兼容性测试

use compat_test::Comparator;

#[test]
fn test_negative_pid_process_group() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_negative_pid_process_group", &["-0", "--", "-99999"]);
}

#[test]
fn test_pid_zero_current_process_group() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_pid_zero_current_process_group", &["-0", "0"]);
}

#[test]
fn test_pid_minus_one_all_processes() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_pid_minus_one_all_processes", &["-0", "--", "-1"]);
}
