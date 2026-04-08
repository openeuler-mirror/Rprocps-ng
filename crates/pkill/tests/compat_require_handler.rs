//! pkill 信号处理器选项 -H/--require-handler 兼容性测试
//!
//! 测试 -H 和 --require-handler 选项，仅向有信号处理器的进程发送信号
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! 已知兼容性问题：
//! - 我们的实现没有实现 -H 选项的信号处理器检查逻辑
//! - 系统 pkill 会检查 /proc/[pid]/status 中的 SigCgt 字段
//! - 我们的实现会匹配所有进程，而不是只匹配有信号处理器的进程
//!
//! _Requirements: 13.1, 13.2_

use compat_test::Comparator;

/// 测试 -H 短选项（匹配不存在的进程）
/// 预期：两者都返回 0（无匹配）
#[test]
fn test_require_handler_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_short_no_match",
        &["-c", "-H", "xyznoexist"],
    );
}

/// 测试 --require-handler 长选项（匹配不存在的进程）
/// 预期：两者都返回 0（无匹配）
#[test]
fn test_require_handler_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_long_no_match",
        &["-c", "--require-handler", "xyznoexist"],
    );
}

/// 测试 -H 短选项匹配存在的进程（使用 init）
///
/// 已知兼容性问题：
/// - 系统 pkill: 检查 init 进程是否有 SIGTERM 处理器，通常返回 0
/// - 我们的实现: 没有实现信号处理器检查，会返回匹配的进程数
///
/// 这个测试展示了 -H 选项实现的差异
#[test]
fn test_require_handler_short_match_init() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_short_match_init",
        &["-c", "-H", "init"],
    );
}

/// 测试 --require-handler 长选项匹配存在的进程
///
/// 已知兼容性问题：同上
#[test]
fn test_require_handler_long_match_init() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_long_match_init",
        &["-c", "--require-handler", "init"],
    );
}

/// 测试 -H 配合 systemd 进程
///
/// 已知兼容性问题：
/// - 系统 pkill -c -H systemd: 返回 0（systemd 通常没有 SIGTERM 处理器）
/// - 我们的实现: 返回匹配的 systemd 进程数（如 4）
///
/// 这是最明显的兼容性差异
#[test]
fn test_require_handler_systemd() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_require_handler_systemd", &["-c", "-H", "systemd"]);
}

/// 测试 --require-handler 配合 systemd 进程（长选项）
#[test]
fn test_require_handler_long_systemd() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_long_systemd",
        &["-c", "--require-handler", "systemd"],
    );
}

/// 测试 -H 配合 -e 显示选项（不存在的进程）
#[test]
fn test_require_handler_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_with_echo",
        &["-e", "-H", "xyznoexist"],
    );
}

/// 测试 --require-handler 配合 --echo 长选项
#[test]
fn test_require_handler_long_with_echo_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_long_with_echo_long",
        &["--echo", "--require-handler", "xyznoexist"],
    );
}

/// 测试 -H 配合 -f 完整命令行匹配
#[test]
fn test_require_handler_with_full() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_with_full",
        &["-c", "-H", "-f", "xyznoexist"],
    );
}

/// 测试 --require-handler 配合 --full 长选项
#[test]
fn test_require_handler_long_with_full_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_long_with_full_long",
        &["-c", "--require-handler", "--full", "xyznoexist"],
    );
}

/// 测试 -H 配合指定信号
#[test]
fn test_require_handler_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_with_signal",
        &["-c", "-H", "--signal", "TERM", "xyznoexist"],
    );
}

/// 测试 --require-handler 配合 -9 信号
#[test]
fn test_require_handler_with_sigkill() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_require_handler_with_sigkill",
        &["-c", "--require-handler", "-9", "xyznoexist"],
    );
}

/// 测试 -H 配合 bash 进程
///
/// 已知兼容性问题：
/// - bash 进程通常有 SIGTERM 处理器
/// - 系统 pkill 会返回有处理器的 bash 进程数
/// - 我们的实现返回所有匹配的 bash 进程数
///
/// 结果可能相同或不同，取决于系统上 bash 进程的信号处理器配置
#[test]
fn test_require_handler_bash() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_require_handler_bash", &["-c", "-H", "bash"]);
}
