//! pkill 基本匹配兼容性测试
//!
//! 测试基本进程匹配功能的兼容性
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 19.1, 19.2, 19.3_

use compat_test::Comparator;

// ============================================================================
// 需求 19.1: 匹配存在的进程
// ============================================================================

/// 测试匹配存在的进程（使用 -0 信号确保安全）
/// 匹配 init 或 systemd 进程
#[test]
fn test_basic_match_existing_process() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all(
        "test_basic_match_existing_process",
        &["-0", "-c", "^(init|systemd)$"],
    );
}

/// 测试匹配 bash 进程（使用 -0 信号确保安全）
#[test]
fn test_basic_match_bash() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_match_bash", &["-0", "-c", "bash"]);
}

/// 测试匹配 sh 进程（使用 -0 信号确保安全）
#[test]
fn test_basic_match_sh() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_match_sh", &["-0", "-c", "sh"]);
}

// ============================================================================
// 需求 19.2: 匹配不存在的进程
// ============================================================================

/// 测试匹配不存在的进程（应返回非零退出码）
#[test]
fn test_basic_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_basic_no_match", &["-c", "xyznoexist"]);
}

/// 测试匹配另一个不存在的进程名
#[test]
fn test_basic_no_match_another() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_basic_no_match_another", &["-c", "abcdefghijk"]);
}

/// 测试匹配带数字的不存在进程名
#[test]
fn test_basic_no_match_with_numbers() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_basic_no_match_with_numbers", &["-c", "noexist12345"]);
}

// ============================================================================
// 需求 19.3: 正则表达式模式
// ============================================================================

/// 测试正则表达式：以 s 开头的进程
#[test]
fn test_basic_regex_starts_with_s() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_regex_starts_with_s", &["-0", "-c", "^s"]);
}

/// 测试正则表达式：以 d 结尾的进程
#[test]
fn test_basic_regex_ends_with_d() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_regex_ends_with_d", &["-0", "-c", "d$"]);
}

/// 测试正则表达式：包含数字的进程
#[test]
fn test_basic_regex_contains_digit() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_regex_contains_digit", &["-0", "-c", "[0-9]"]);
}

/// 测试正则表达式：精确匹配 init 或 systemd
#[test]
fn test_basic_regex_exact_match() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all(
        "test_basic_regex_exact_match",
        &["-0", "-c", "^(init|systemd)$"],
    );
}

/// 测试正则表达式：匹配任意字符
#[test]
fn test_basic_regex_any_char() {
    let mut comparator = Comparator::new("pkill");
    // 匹配以 b 开头，后面跟任意字符，再跟 sh 的进程（如 bash）
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_regex_any_char", &["-0", "-c", "^b.sh$"]);
}

/// 测试正则表达式：字符类
#[test]
fn test_basic_regex_char_class() {
    let mut comparator = Comparator::new("pkill");
    // 匹配以 s 或 b 开头的进程
    // 使用 -0 信号，只检查进程是否存在，不发送任何信号
    comparator.compare_all("test_basic_regex_char_class", &["-0", "-c", "^[sb]"]);
}

/// 测试正则表达式：不匹配的模式
#[test]
fn test_basic_regex_no_match() {
    let mut comparator = Comparator::new("pkill");
    // 匹配以 xyz 开头的进程（应该不存在）
    comparator.compare_all("test_basic_regex_no_match", &["-c", "^xyz"]);
}
