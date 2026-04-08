//! ps 错误处理兼容性测试
//!
//! 测试无效选项、无效参数等错误场景的兼容性。
//!
//! ## API 选择说明
//!
//! 这些测试使用 `compare_header`，因为错误信息是静态内容，应该与原生 ps 实现
//! 完全一致（包括退出码、标准输出和标准错误）。
//!
//! 注意：系统 ps 的 stderr 包含完整程序路径（如 /usr/bin/ps），而我们的实现
//! 只输出程序名（ps）。测试会验证错误信息格式的一致性。

use compat_test::Comparator;

/// 测试无效长选项 (--invalid-option)
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_long_option", &["--invalid-option"]);
}

/// 测试无效短选项 (-z)
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_short_option", &["-z"]);
}

/// 测试无效 PID 参数 (-p invalid)
#[test]
fn test_invalid_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_pid", &["-p", "invalid"]);
}

/// 测试无效用户参数 (-u invalid_user)
#[test]
fn test_invalid_user() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_user", &["-u", "invalid_user"]);
}

/// 测试无效组参数 (-G invalid_group)
#[test]
fn test_invalid_group() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_group", &["-G", "invalid_group"]);
}

/// 测试无效格式说明符 (-o invalid_format)
#[test]
fn test_invalid_format() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_format", &["-o", "invalid_format"]);
}

/// 测试无效排序键 (--sort invalid_key)
#[test]
fn test_invalid_sort_key() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_invalid_sort_key", &["--sort", "invalid_key"]);
}

/// 测试不存在的 PID (-p 999999999)
///
/// 使用 compare_header 因为这是正常输出场景（空结果）
#[test]
fn test_nonexistent_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_nonexistent_pid", &["-p", "999999999"]);
}
