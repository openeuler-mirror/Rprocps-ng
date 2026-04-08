//! 终端选择兼容性测试
//!
//! 本测试模块验证 skill 工具的终端选择功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-t` 和 `--tty` 选项，以及各种终端名称格式。
//!
//! 为了安全测试，所有测试都使用模拟模式（`-n`）。

use compat_test::Comparator;

/// 测试 `-t <tty>` 短选项指定 pts/0
#[test]
fn test_tty_short_pts0() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_short_pts0", &["-t", "pts/0", "-n"]);
}

/// 测试 `-t <tty>` 短选项指定 tty1
#[test]
fn test_tty_short_tty1() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_short_tty1", &["-t", "tty1", "-n"]);
}

/// 测试 `--tty <tty>` 长选项指定 pts/0
#[test]
fn test_tty_long_pts0() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_long_pts0", &["--tty", "pts/0", "-n"]);
}

/// 测试 `--tty <tty>` 长选项指定 tty1
#[test]
fn test_tty_long_tty1() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_long_tty1", &["--tty", "tty1", "-n"]);
}

/// 测试多个 `-t` 选项
#[test]
fn test_tty_multiple() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_multiple", &["-t", "pts/0", "-t", "tty1", "-n"]);
}

/// 测试数字格式终端名（0 -> pts/0）
#[test]
fn test_tty_number_format() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_number_format", &["-t", "0", "-n"]);
}

/// 测试数字格式终端名（1 -> pts/1）
#[test]
fn test_tty_number_format_1() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_number_format_1", &["-t", "1", "-n"]);
}

/// 测试完整路径终端名（/dev/pts/0）
#[test]
fn test_tty_full_path_pts() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_full_path_pts", &["-t", "/dev/pts/0", "-n"]);
}

/// 测试完整路径终端名（/dev/tty1）
#[test]
fn test_tty_full_path_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_full_path_tty", &["-t", "/dev/tty1", "-n"]);
}

/// 测试终端选择与信号 0 组合
#[test]
fn test_tty_with_signal_zero() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_with_signal_zero",
        &["-s", "0", "-t", "pts/0", "-n"],
    );
}

/// 测试终端选择与详细输出组合
#[test]
fn test_tty_with_verbose() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_with_verbose", &["-v", "-t", "pts/0", "-n"]);
}

/// 测试终端选择与信号名称组合
#[test]
fn test_tty_with_signal_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_with_signal_name",
        &["-s", "TERM", "-t", "pts/0", "-n"],
    );
}

/// 测试终端选择与传统信号格式组合
#[test]
fn test_tty_with_traditional_signal() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_with_traditional_signal",
        &["-9", "-t", "pts/0", "-n"],
    );
}

/// 测试多个终端与信号组合
#[test]
fn test_tty_multiple_with_signal() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_multiple_with_signal",
        &["-s", "TERM", "-t", "pts/0", "-t", "tty1", "-n"],
    );
}

/// 测试数字格式终端与信号组合
#[test]
fn test_tty_number_with_signal() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_number_with_signal", &["-s", "0", "-t", "0", "-n"]);
}
