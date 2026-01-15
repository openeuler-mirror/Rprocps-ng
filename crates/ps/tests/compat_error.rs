//! ps 错误处理兼容性测试
//!
//! 测试无效选项、无效参数等错误场景的兼容性。
//!
//! _Requirements: 12.1-12.8_
//!
//! 注意：由于系统 ps 的 stderr 包含完整程序路径（如 /usr/bin/ps），
//! 而我们的实现只输出程序名（ps），因此无效选项测试使用 compare_all
//! 来忽略 stderr 差异，只对比退出码和 stdout。

use compat_test::Comparator;

// ============================================================================
// 需求 12.1: 无效长选项测试
// ============================================================================

/// 测试无效长选项（--invalid-option）
/// 使用 compare_all 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_long_option", &["--invalid-option"]);
}

// ============================================================================
// 需求 12.2: 无效短选项测试
// ============================================================================

/// 测试无效短选项（-z）
/// 使用 compare_all 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_short_option", &["-z"]);
}

// ============================================================================
// 需求 12.3: 无效 PID 参数测试
// ============================================================================

/// 测试无效 PID 参数（-p invalid）
#[test]
fn test_invalid_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_pid", &["-p", "invalid"]);
}

// ============================================================================
// 需求 12.4: 无效用户参数测试
// ============================================================================

/// 测试无效用户参数（-u invalid_user）
#[test]
fn test_invalid_user() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_user", &["-u", "invalid_user"]);
}

// ============================================================================
// 需求 12.5: 无效组参数测试
// ============================================================================

/// 测试无效组参数（-G invalid_group）
#[test]
fn test_invalid_group() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_group", &["-G", "invalid_group"]);
}

// ============================================================================
// 需求 12.6: 无效格式说明符测试
// ============================================================================

/// 测试无效格式说明符（-o invalid_format）
#[test]
fn test_invalid_format() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_format", &["-o", "invalid_format"]);
}

// ============================================================================
// 需求 12.7: 无效排序键测试
// ============================================================================

/// 测试无效排序键（--sort invalid_key）
#[test]
fn test_invalid_sort_key() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_invalid_sort_key", &["--sort", "invalid_key"]);
}

// ============================================================================
// 需求 12.8: 不存在的 PID 测试
// ============================================================================

/// 测试不存在的 PID（-p 999999999）
/// 使用 compare_all 因为这是正常输出场景（空结果）
#[test]
fn test_nonexistent_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_all("test_nonexistent_pid", &["-p", "999999999"]);
}
