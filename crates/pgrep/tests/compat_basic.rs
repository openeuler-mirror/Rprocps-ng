//! pgrep 基本匹配兼容性测试
//!
//! 测试基本进程名匹配、不存在的进程名、正则表达式模式
//!
//! _Requirements: 4.1, 4.2, 4.3_

use compat_test::Comparator;

// ============================================================================
// 需求 4.1: 常见进程名匹配测试
// ============================================================================

/// 测试匹配 init 进程
#[test]
fn test_basic_init() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_basic_init", &["init"]);
}

/// 测试匹配 systemd 进程
#[test]
fn test_basic_systemd() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_basic_systemd", &["systemd"]);
}

// ============================================================================
// 需求 4.2: 不存在的进程名测试
// ============================================================================

/// 测试不存在的进程名
#[test]
fn test_nonexistent_process() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_nonexistent_process", &["xyznoexist"]);
}

// ============================================================================
// 需求 4.3: 正则表达式模式测试
// ============================================================================

/// 测试正则表达式模式：匹配以 s 开头的进程
#[test]
fn test_regex_starts_with() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_regex_starts_with", &["^s"]);
}

/// 测试正则表达式模式：匹配以 d 结尾的进程
#[test]
fn test_regex_ends_with() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_regex_ends_with", &["d$"]);
}

/// 测试正则表达式模式：匹配包含数字的进程名
#[test]
fn test_regex_contains_digit() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_regex_contains_digit", &["[0-9]"]);
}

/// 测试正则表达式模式：使用点号匹配任意字符
#[test]
fn test_regex_dot() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_regex_dot", &["s.s"]);
}

/// 测试正则表达式模式：使用星号匹配零个或多个字符
#[test]
fn test_regex_star() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_regex_star", &["sys.*"]);
}
