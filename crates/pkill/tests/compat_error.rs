//! pkill 错误处理兼容性测试
//!
//! 测试各种错误场景的兼容性
//!
//! _Requirements: 18.1, 18.2, 18.3, 18.4, 18.5, 18.6, 18.7, 18.8, 18.9_
//!
//! 注意：由于系统 pkill 的 stderr 包含完整程序路径（如 /usr/bin/pkill），
//! 而我们的实现只输出程序名（pkill），因此大多数错误测试使用 compare_stdout
//! 来忽略 stderr 差异，只对比退出码和 stdout。

use compat_test::Comparator;

// ============================================================================
// 需求 18.1: 无效长选项测试
// ============================================================================

/// 测试无效长选项（--invalid-option）
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_long_option() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stdout("test_invalid_long_option", &["--invalid-option"]);
}

// ============================================================================
// 需求 18.2: 无效短选项测试
// ============================================================================

/// 测试无效短选项（-z）
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_invalid_short_option() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stdout("test_invalid_short_option", &["-z"]);
}

// ============================================================================
// 需求 18.3: 无效用户名测试
// ============================================================================

/// 测试无效用户名（-u invalid_user）
#[test]
fn test_invalid_user() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_invalid_user",
        &["-u", "invalid_user_xyz", "xyznoexist"],
    );
}

// ============================================================================
// 需求 18.4: 无效组名测试
// ============================================================================

/// 测试无效组名（-G invalid_group）
#[test]
fn test_invalid_group() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_invalid_group",
        &["-G", "invalid_group_xyz", "xyznoexist"],
    );
}

// ============================================================================
// 需求 18.5: 无效运行状态测试
// ============================================================================

/// 测试无效运行状态（-r X）
#[test]
fn test_invalid_runstate() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr("test_invalid_runstate", &["-r", "X", "xyznoexist"]);
}

// ============================================================================
// 需求 18.6: 无效正则表达式测试
// ============================================================================

/// 测试无效正则表达式
#[test]
fn test_invalid_regex() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr("test_invalid_regex", &["-c", "[invalid"]);
}

// ============================================================================
// 需求 18.7: 缺少参数测试
// ============================================================================

/// 测试不提供任何模式参数
#[test]
fn test_missing_pattern() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr("test_missing_pattern", &[]);
}

// ============================================================================
// 需求 18.8: 无效信号测试
// ============================================================================

/// 测试无效信号名称（--signal INVALID）
#[test]
fn test_invalid_signal_name() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_invalid_signal_name",
        &["--signal", "INVALID", "xyznoexist"],
    );
}

/// 测试无效信号编号（--signal 999）
#[test]
fn test_invalid_signal_number() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_invalid_signal_number",
        &["--signal", "999", "xyznoexist"],
    );
}

// ============================================================================
// 需求 18.9: 缺少秒数参数测试
// ============================================================================

/// 测试 -O 但不提供秒数参数
/// 使用 compare_stdout 忽略 stderr（stderr 包含程序路径，路径不同）
#[test]
fn test_missing_older_seconds() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stdout("test_missing_older_seconds", &["-O"]);
}
