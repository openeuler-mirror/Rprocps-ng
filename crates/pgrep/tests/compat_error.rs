//! pgrep 错误处理兼容性测试
//!
//! 测试各种错误场景的兼容性
//!
//! _Requirements: 15_
//!
//! 注意：由于系统 pgrep 的 stderr 包含完整程序路径（如 /usr/bin/pgrep），
//! 而我们的实现只输出程序名（pgrep），因此大多数错误测试使用 compare_stdout
//! 来忽略 stderr 差异，只对比退出码和 stdout。

use compat_test::Comparator;

// ============================================================================
// 需求 15.1: 无效长选项测试
// ============================================================================

/// 测试无效长选项（--invalid-option）
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stdout("test_invalid_long_option", &["--invalid-option"]);
}

// ============================================================================
// 需求 15.2-15.9: 其他错误测试
// 注意：系统 pgrep 的 stderr 包含完整路径，使用 compare_stdout 忽略 stderr
// ============================================================================

/// 测试无效短选项（-z）
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stdout("test_invalid_short_option", &["-z"]);
}

/// 测试无效 UID（-u invalid_user）
#[test]
fn test_invalid_uid() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_invalid_uid", &["-u", "invalid_user"]);
}

/// 测试无效 GID（-G invalid_group）
#[test]
fn test_invalid_gid() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_invalid_gid", &["-G", "invalid_group"]);
}

/// 测试无效运行状态（-r X）
#[test]
fn test_invalid_runstate() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_invalid_runstate", &["-r", "X"]);
}

/// 测试无效正则表达式
#[test]
fn test_invalid_regex() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_invalid_regex", &["[invalid"]);
}

/// 测试不提供任何模式参数
#[test]
fn test_missing_pattern() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_missing_pattern", &[]);
}

/// 测试 -d 但不提供分隔符参数
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_missing_delimiter() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stdout("test_missing_delimiter", &["-d"]);
}

/// 测试 -O 但不提供秒数参数
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_missing_older_seconds() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stdout("test_missing_older_seconds", &["-O"]);
}
