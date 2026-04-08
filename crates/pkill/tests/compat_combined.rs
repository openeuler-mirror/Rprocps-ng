//! pkill 组合选项兼容性测试
//!
//! 测试多个选项组合使用时的行为与系统 pkill 一致性
//! 配合 -c 计数模式或不存在的进程名确保安全（不实际发送信号）
//!
//! _Requirements: 17.1, 17.2, 17.3, 17.4, 17.5, 17.6, 17.7, 17.8, 17.9_

use compat_test::Comparator;

// 使用一个不存在的进程名，确保安全
const SAFE_PATTERN: &str = "xyznoexist";

/// 测试 -e -c 组合（显示被影响进程和计数）
/// _Requirements: 17.1_
#[test]
fn test_combined_echo_count() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_combined_echo_count", &["-e", "-c", SAFE_PATTERN]);
}

/// 测试 --echo --count 长选项组合
/// _Requirements: 17.1_
#[test]
fn test_combined_echo_count_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_count_long",
        &["--echo", "--count", SAFE_PATTERN],
    );
}

/// 测试 -f -x 组合（完整命令行精确匹配）
/// _Requirements: 17.2_
#[test]
fn test_combined_full_exact() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_full_exact",
        &["-c", "-f", "-x", SAFE_PATTERN],
    );
}

/// 测试 --full --exact 长选项组合
/// _Requirements: 17.2_
#[test]
fn test_combined_full_exact_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_full_exact_long",
        &["-c", "--full", "--exact", SAFE_PATTERN],
    );
}

/// 测试 -f -i 组合（完整命令行大小写不敏感匹配）
/// _Requirements: 17.3_
#[test]
fn test_combined_full_ignore_case() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_full_ignore_case",
        &["-c", "-f", "-i", SAFE_PATTERN],
    );
}

/// 测试 --full --ignore-case 长选项组合
/// _Requirements: 17.3_
#[test]
fn test_combined_full_ignore_case_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_full_ignore_case_long",
        &["-c", "--full", "--ignore-case", SAFE_PATTERN],
    );
}

/// 测试 -n -u 组合（选择指定用户的最新进程）
/// _Requirements: 17.4_
#[test]
fn test_combined_newest_euid() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_newest_euid",
        &["-c", "-n", "-u", "root", SAFE_PATTERN],
    );
}

/// 测试 --newest --euid 长选项组合
/// _Requirements: 17.4_
#[test]
fn test_combined_newest_euid_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_newest_euid_long",
        &["-c", "--newest", "--euid", "root", SAFE_PATTERN],
    );
}

/// 测试 -o -u 组合（选择指定用户的最旧进程）
/// _Requirements: 17.5_
#[test]
fn test_combined_oldest_euid() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_oldest_euid",
        &["-c", "-o", "-u", "root", SAFE_PATTERN],
    );
}

/// 测试 --oldest --euid 长选项组合
/// _Requirements: 17.5_
#[test]
fn test_combined_oldest_euid_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_oldest_euid_long",
        &["-c", "--oldest", "--euid", "root", SAFE_PATTERN],
    );
}

/// 测试 -9 -f -x 组合（发送 SIGKILL 并完整命令行精确匹配）
/// _Requirements: 17.6_
#[test]
fn test_combined_signal_full_exact() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_signal_full_exact",
        &["-c", "-9", "-f", "-x", SAFE_PATTERN],
    );
}

/// 测试 --signal KILL --full --exact 长选项组合
/// _Requirements: 17.6_
#[test]
fn test_combined_signal_full_exact_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_signal_full_exact_long",
        &["-c", "--signal", "KILL", "--full", "--exact", SAFE_PATTERN],
    );
}

/// 测试 -e -f -u 组合（显示被影响进程并按用户和完整命令行过滤）
/// _Requirements: 17.7_
#[test]
fn test_combined_echo_full_euid() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_full_euid",
        &["-e", "-f", "-u", "root", SAFE_PATTERN],
    );
}

/// 测试 --echo --full --euid 长选项组合
/// _Requirements: 17.7_
#[test]
fn test_combined_echo_full_euid_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_full_euid_long",
        &["--echo", "--full", "--euid", "root", SAFE_PATTERN],
    );
}

/// 测试 -c -r 组合（计数并按运行状态过滤）
/// _Requirements: 17.8_
#[test]
fn test_combined_count_runstates() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_runstates",
        &["-c", "-r", "S", SAFE_PATTERN],
    );
}

/// 测试 --count --runstates 长选项组合
/// _Requirements: 17.8_
#[test]
fn test_combined_count_runstates_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_runstates_long",
        &["--count", "--runstates", "S", SAFE_PATTERN],
    );
}

/// 测试 -e -A 组合（显示被影响进程并排除祖先进程）
/// _Requirements: 17.9_
#[test]
fn test_combined_echo_ignore_ancestors() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_ignore_ancestors",
        &["-e", "-A", SAFE_PATTERN],
    );
}

/// 测试 --echo --ignore-ancestors 长选项组合
/// _Requirements: 17.9_
#[test]
fn test_combined_echo_ignore_ancestors_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_ignore_ancestors_long",
        &["--echo", "--ignore-ancestors", SAFE_PATTERN],
    );
}

// ============================================================================
// 额外的组合测试场景
// ============================================================================

/// 测试 -f -x -i 三选项组合（完整命令行精确匹配且大小写不敏感）
#[test]
fn test_combined_full_exact_ignore_case() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_full_exact_ignore_case",
        &["-c", "-f", "-x", "-i", SAFE_PATTERN],
    );
}

/// 测试 -n -o 互斥选项（最新和最旧同时使用）
/// 验证系统如何处理互斥选项
#[test]
fn test_combined_newest_oldest() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_newest_oldest",
        &["-c", "-n", "-o", SAFE_PATTERN],
    );
}

/// 测试 -e -c -f -u 多选项组合
#[test]
fn test_combined_echo_count_full_euid() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_echo_count_full_euid",
        &["-e", "-c", "-f", "-u", "root", SAFE_PATTERN],
    );
}

/// 测试 -c -A -f 组合（计数、排除祖先、完整命令行匹配）
#[test]
fn test_combined_count_ignore_ancestors_full() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_ignore_ancestors_full",
        &["-c", "-A", "-f", SAFE_PATTERN],
    );
}

/// 测试 -c -u -G 组合（计数并按用户和组过滤）
#[test]
fn test_combined_count_euid_group() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_euid_group",
        &["-c", "-u", "root", "-G", "root", SAFE_PATTERN],
    );
}

/// 测试 -c -P -s 组合（计数并按父进程和会话过滤）
#[test]
fn test_combined_count_parent_session() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_parent_session",
        &["-c", "-P", "1", "-s", "0", SAFE_PATTERN],
    );
}

/// 测试 -c -r -u 组合（计数并按运行状态和用户过滤）
#[test]
fn test_combined_count_runstates_euid() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_count_runstates_euid",
        &["-c", "-r", "S", "-u", "root", SAFE_PATTERN],
    );
}

/// 测试 -0 -c -f 组合（信号 0 检查进程存在性）
#[test]
fn test_combined_signal_zero_count_full() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_combined_signal_zero_count_full",
        &["-0", "-c", "-f", SAFE_PATTERN],
    );
}
