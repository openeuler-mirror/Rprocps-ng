//! pkill 队列信号选项 -q/--queue 兼容性测试
//!
//! 测试 -q 和 --queue 选项，使用 sigqueue 发送信号并传递整数值
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 14.1, 14.2_

use compat_test::Comparator;

/// 测试 -q 短选项（匹配不存在的进程）
/// 预期：两者都返回 0（无匹配）
#[test]
fn test_queue_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_short_no_match",
        &["-c", "-q", "42", "xyznoexist"],
    );
}

/// 测试 --queue 长选项（匹配不存在的进程）
/// 预期：两者都返回 0（无匹配）
#[test]
fn test_queue_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_no_match",
        &["-c", "--queue", "42", "xyznoexist"],
    );
}

/// 测试 -q 短选项传递值 0
#[test]
fn test_queue_short_value_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_short_value_zero",
        &["-c", "-q", "0", "xyznoexist"],
    );
}

/// 测试 --queue 长选项传递值 0
#[test]
fn test_queue_long_value_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_value_zero",
        &["-c", "--queue", "0", "xyznoexist"],
    );
}

/// 测试 -q 短选项传递负值
///
/// 已知限制（原生 pkill 也有此限制）：
/// - 原生 pkill: 将 `-1` 解释为信号选项（SIGHUP），而不是 `-q` 的值
/// - 我们的实现: 与原生 pkill 行为一致
///
/// 这是因为 `-1` 符合传统信号格式（如 `-9`, `-15`），会被优先解释为信号
/// 当 `-1` 被解释为信号时，`xyznoexist` 变成 `-q` 的值，没有匹配模式，
/// 所以两者都会报错 "no matching criteria specified" 并返回退出码 2。
#[test]
fn test_queue_short_negative_value() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_short_negative_value",
        &["-c", "-q", "-1", "xyznoexist"],
    );
}

/// 测试 --queue 长选项传递负值
///
/// 已知限制（原生 pkill 也有此限制）：
/// - 原生 pkill: 将 `-1` 解释为信号选项（SIGHUP），而不是 `--queue` 的值
/// - 我们的实现: 与原生 pkill 行为一致
///
/// 这是因为 `-1` 符合传统信号格式（如 `-9`, `-15`），会被优先解释为信号
/// 当 `-1` 被解释为信号时，`xyznoexist` 变成 `--queue` 的值，没有匹配模式，
/// 所以两者都会报错 "no matching criteria specified" 并返回退出码 2。
#[test]
fn test_queue_long_negative_value() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_negative_value",
        &["-c", "--queue", "-1", "xyznoexist"],
    );
}

/// 测试 -q 短选项传递大正值
#[test]
fn test_queue_short_large_value() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_short_large_value",
        &["-c", "-q", "2147483647", "xyznoexist"],
    );
}

/// 测试 --queue 长选项传递大正值
#[test]
fn test_queue_long_large_value() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_large_value",
        &["-c", "--queue", "2147483647", "xyznoexist"],
    );
}

/// 测试 -q 配合 -e 显示选项（不存在的进程）
#[test]
fn test_queue_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_queue_with_echo", &["-e", "-q", "42", "xyznoexist"]);
}

/// 测试 --queue 配合 --echo 长选项
#[test]
fn test_queue_long_with_echo_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_echo_long",
        &["--echo", "--queue", "42", "xyznoexist"],
    );
}

/// 测试 -q 配合 -f 完整命令行匹配
#[test]
fn test_queue_with_full() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_full",
        &["-c", "-q", "42", "-f", "xyznoexist"],
    );
}

/// 测试 --queue 配合 --full 长选项
#[test]
fn test_queue_long_with_full_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_full_long",
        &["-c", "--queue", "42", "--full", "xyznoexist"],
    );
}

/// 测试 -q 配合指定信号
#[test]
fn test_queue_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_signal",
        &["-c", "-q", "42", "--signal", "TERM", "xyznoexist"],
    );
}

/// 测试 --queue 配合 -9 信号
#[test]
fn test_queue_with_sigkill() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_sigkill",
        &["-c", "--queue", "42", "-9", "xyznoexist"],
    );
}

/// 测试 -q 配合 -x 精确匹配
#[test]
fn test_queue_with_exact() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_exact",
        &["-c", "-q", "42", "-x", "xyznoexist"],
    );
}

/// 测试 --queue 配合 --exact 长选项
#[test]
fn test_queue_long_with_exact_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_exact_long",
        &["-c", "--queue", "42", "--exact", "xyznoexist"],
    );
}

/// 测试 -q 配合 -i 大小写不敏感
#[test]
fn test_queue_with_ignore_case() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_ignore_case",
        &["-c", "-q", "42", "-i", "XYZNOEXIST"],
    );
}

/// 测试 --queue 配合 --ignore-case 长选项
#[test]
fn test_queue_long_with_ignore_case_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_ignore_case_long",
        &["-c", "--queue", "42", "--ignore-case", "XYZNOEXIST"],
    );
}

/// 测试 -q 配合 -n 最新进程选择
#[test]
fn test_queue_with_newest() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_newest",
        &["-c", "-q", "42", "-n", "xyznoexist"],
    );
}

/// 测试 --queue 配合 --newest 长选项
#[test]
fn test_queue_long_with_newest_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_newest_long",
        &["-c", "--queue", "42", "--newest", "xyznoexist"],
    );
}

/// 测试 -q 配合 -o 最旧进程选择
#[test]
fn test_queue_with_oldest() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_with_oldest",
        &["-c", "-q", "42", "-o", "xyznoexist"],
    );
}

/// 测试 --queue 配合 --oldest 长选项
#[test]
fn test_queue_long_with_oldest_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_queue_long_with_oldest_long",
        &["-c", "--queue", "42", "--oldest", "xyznoexist"],
    );
}
