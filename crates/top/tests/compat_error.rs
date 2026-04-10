//! top 错误处理兼容性测试
//!
//! 测试各种错误情况的错误消息和退出码。
//! 使用 compare_all() 因为错误消息是静态的，应该与原版完全一致。

use compat_test::Comparator;

/// 测试无效参数 `--invalid`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_option() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_option", &["--invalid"]);
}

/// 测试无效延迟值 `-d abc`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_delay() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_delay", &["-d", "abc"]);
}

/// 测试无效迭代次数 `-n abc`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_iterations() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_iterations", &["-n", "abc"]);
}

/// 测试无效内存单位（摘要区）`-E x`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_memory_unit_summary() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_memory_unit_summary", &["-E", "x"]);
}

/// 测试无效内存单位（任务区）`-e x`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_memory_unit_task() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_memory_unit_task", &["-e", "x"]);
}

/// 测试无效排序字段 `-o INVALID`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_sort_field() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_sort_field", &["-o", "INVALID"]);
}

/// 测试无效宽度值 `-w abc`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_invalid_width() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_invalid_width", &["-w", "abc"]);
}

/// 测试不存在的 PID `-p 999999`
///
/// 注意：原版 top 对不存在的 PID 不报错，只是显示空的进程列表。
/// 由于输出包含动态数据（时间、用户数等），无法进行精确比较。
/// 此测试已禁用，因为它不是真正的错误情况。
#[test]
#[ignore]
fn test_error_nonexistent_pid() {
    let mut comparator = Comparator::new("top");
    comparator.compare_header("test_error_nonexistent_pid", &["-b", "-n", "1", "-p", "999999"]);
}

/// 测试不存在的用户 `-u nonexistentuser`
///
/// 验证：
/// - 命令返回非零退出码
/// - 错误消息与原版一致
#[test]
fn test_error_nonexistent_user() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_error_nonexistent_user", &["-b", "-n", "1", "-u", "nonexistentuser"]);
}
