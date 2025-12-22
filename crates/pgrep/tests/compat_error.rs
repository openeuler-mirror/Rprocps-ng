//! pgrep 错误处理兼容性测试
//!
//! 测试各种错误场景的兼容性
//! 包括无效选项、无效参数、缺少参数等
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 14.1-14.9**
//!
//! 注意：需求 14.10-14.12 的互斥选项测试已移除，因为 procps-ng 实际上
//! 不检测这些互斥选项（-n -o、-l -a、-c -l 可以一起使用）。

use compat_test::tools::pgrep::{run_pgrep_error_compat_test, run_pgrep_error_compat_test_stdout_only};

// ============================================================================
// 需求 14.1-14.2: 无效选项测试
// ============================================================================

/// 测试无效长选项（--invalid-option）
/// 只对比退出码和标准输出，忽略标准错误差异
/// （因为 stderr 中的 pgrep 路径格式不同）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 2: 标准输出一致性**
/// **Validates: Requirements 14.1**
#[test]
fn test_invalid_long_option() {
    run_pgrep_error_compat_test_stdout_only(
        "pgrep_error",
        "test_invalid_long_option",
        &["--invalid-option"],
    );
}

/// 测试无效短选项（-z）
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.2**
#[test]
fn test_invalid_short_option() {
    run_pgrep_error_compat_test("pgrep_error", "test_invalid_short_option", &["-z"]);
}

// ============================================================================
// 需求 14.3-14.6: 无效参数测试
// ============================================================================

/// 测试无效 UID（-u invalid_user）
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.3**
#[test]
fn test_invalid_uid() {
    run_pgrep_error_compat_test("pgrep_error", "test_invalid_uid", &["-u", "invalid_user"]);
}

/// 测试无效 GID（-G invalid_group）
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.4**
#[test]
fn test_invalid_gid() {
    run_pgrep_error_compat_test("pgrep_error", "test_invalid_gid", &["-G", "invalid_group"]);
}

/// 测试无效运行状态（-r X）
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.5**
#[test]
fn test_invalid_runstate() {
    run_pgrep_error_compat_test("pgrep_error", "test_invalid_runstate", &["-r", "X"]);
}

/// 测试无效正则表达式
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.6**
#[test]
fn test_invalid_regex() {
    run_pgrep_error_compat_test("pgrep_error", "test_invalid_regex", &["[invalid"]);
}

// ============================================================================
// 需求 14.7-14.9: 缺少参数测试
// ============================================================================

/// 测试不提供任何模式参数
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.7**
#[test]
fn test_missing_pattern() {
    run_pgrep_error_compat_test("pgrep_error", "test_missing_pattern", &[]);
}

/// 测试 -d 但不提供分隔符参数
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.8**
#[test]
fn test_missing_delimiter() {
    run_pgrep_error_compat_test("pgrep_error", "test_missing_delimiter", &["-d"]);
}

/// 测试 -O 但不提供秒数参数
/// 使用错误对比模式（过滤 stderr 中的程序路径）
///
/// **Feature: pgrep-compat-test, Property 1: 退出码一致性**
/// **Feature: pgrep-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 14.9**
#[test]
fn test_missing_older_seconds() {
    run_pgrep_error_compat_test("pgrep_error", "test_missing_older_seconds", &["-O"]);
}

// ============================================================================
// 需求 14.10-14.12: 互斥选项测试
// 注意：procps-ng 实际上不检测这些互斥选项，它们可以一起使用。
// 因此这些测试已被移除。
// ============================================================================
