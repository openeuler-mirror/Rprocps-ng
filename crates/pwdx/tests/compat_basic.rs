//! pwdx 基本功能兼容性测试
//!
//! 本测试模块验证 pwdx 工具的基本 PID 查询功能与原生 procps-ng pwdx 工具的兼容性。
//! 测试包括单个 PID、多个 PID 以及当前进程 PID 的查询场景。

use compat_test::Comparator;

/// 测试单个有效 PID 的工作目录查询
///
/// 使用当前进程的 PID 进行测试，验证输出格式和内容与原生实现一致
#[test]
fn test_single_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_single_pid", &[&pid]);
}

/// 测试多个有效 PID 的工作目录查询
///
/// 使用系统进程 PID（PID 1 和当前进程）进行测试，验证多行输出与原生实现一致
#[test]
fn test_multiple_pids() {
    let current_pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_multiple_pids", &["1", &current_pid]);
}

/// 测试当前进程 PID 的专门场景
///
/// 专门测试当前进程的工作目录查询，确保在这个常见场景下的兼容性
#[test]
fn test_current_process() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pwdx");
    comparator.compare_header("test_current_process", &[&pid]);
}
