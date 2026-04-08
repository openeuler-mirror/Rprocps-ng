//! pkill 启动时间过滤选项 -O/--older 兼容性测试
//!
//! 测试 -O 和 --older 选项，仅选择启动超过指定秒数的进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 5.5, 5.6_

use compat_test::Comparator;

/// 测试 -O 短选项（匹配不存在的进程）
#[test]
fn test_older_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_older_short_no_match",
        &["-O", "1", "-c", "xyznoexist"],
    );
}

/// 测试 --older 长选项（匹配不存在的进程）
#[test]
fn test_older_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_older_long_no_match",
        &["--older", "1", "-c", "xyznoexist"],
    );
}

/// 测试 -O 匹配存在的进程（init/systemd，启动超过 0 秒）
#[test]
fn test_older_short_match() {
    let mut comparator = Comparator::new("pkill");
    // 使用 0 秒，匹配 init/systemd（稳定的系统进程）
    comparator.compare_header(
        "test_older_short_match",
        &["-O", "0", "-c", "^(init|systemd)$"],
    );
}

/// 测试 --older 匹配存在的进程
#[test]
fn test_older_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_older_long_match",
        &["--older", "0", "-c", "^(init|systemd)$"],
    );
}

/// 测试 -O 配合较大秒数（可能无匹配）
#[test]
fn test_older_large_seconds() {
    let mut comparator = Comparator::new("pkill");
    // 使用很大的秒数，可能没有进程启动这么久
    comparator.compare_header(
        "test_older_large_seconds",
        &["-O", "999999999", "-c", "xyznoexist"],
    );
}

/// 测试 --older 配合 -0 信号（不发送信号，只检查进程）
#[test]
fn test_older_with_signal_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_older_with_signal_zero",
        &["--older", "0", "-0", "-c", "^(init|systemd)$"],
    );
}

/// 测试 -O 配合 -e 显示模式
#[test]
fn test_older_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_older_with_echo",
        &["-O", "1", "-e", "-c", "xyznoexist"],
    );
}

/// 测试 --older 配合 init/systemd（长时间运行的进程）
#[test]
fn test_older_with_init() {
    let mut comparator = Comparator::new("pkill");
    // init/systemd 通常运行很长时间
    comparator.compare_header(
        "test_older_with_init",
        &["--older", "1", "-c", "^(init|systemd)$"],
    );
}
