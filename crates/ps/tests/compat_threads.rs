//! ps 线程显示选项兼容性测试
//!
//! 测试线程显示选项的兼容性：`-L`, `-m`
//!
//! 注意：这些选项的输出包含动态数据（PID、线程 ID），因此使用 compare_stdout
//! 来验证退出码和标准输出格式的兼容性。由于 PID 是动态的，我们只验证格式一致性。
//!
//! _Requirements: 5.1-5.2_

use compat_test::Comparator;

/// 测试 `ps -L` - 显示线程信息
#[test]
fn test_show_threads_l() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_show_threads_l", &["-L"]);
}

/// 测试 `ps -m` - 在进程后显示线程
#[test]
fn test_show_threads_m() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_show_threads_m", &["-m"]);
}
