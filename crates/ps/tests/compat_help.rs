//! ps --help 选项兼容性测试
//!
//! 测试 `--help` 及其所有子命令与原生 ps 的兼容性。
//!
//! ## API 选择说明
//!
//! 这些测试使用 `compare_header`，因为帮助信息是静态内容，应该与原生 ps 实现
//! 完全一致（包括退出码、标准输出和标准错误）。

use compat_test::Comparator;

/// 测试 `ps --help`
#[test]
fn test_help() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help", &["--help"]);
}

/// 测试 `ps --help simple`
#[test]
fn test_help_simple() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_simple", &["--help", "simple"]);
}

/// 测试 `ps --help list`
#[test]
fn test_help_list() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_list", &["--help", "list"]);
}

/// 测试 `ps --help output`
#[test]
fn test_help_output() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_output", &["--help", "output"]);
}

/// 测试 `ps --help threads`
#[test]
fn test_help_threads() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_threads", &["--help", "threads"]);
}

/// 测试 `ps --help misc`
#[test]
fn test_help_misc() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_misc", &["--help", "misc"]);
}

/// 测试 `ps --help all`
#[test]
fn test_help_all() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_all", &["--help", "all"]);
}

/// 测试 `ps --help s` (simple 的简写)
#[test]
fn test_help_s() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_s", &["--help", "s"]);
}

/// 测试 `ps --help l` (list 的简写)
#[test]
fn test_help_l() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_l", &["--help", "l"]);
}

/// 测试 `ps --help o` (output 的简写)
#[test]
fn test_help_o() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_o", &["--help", "o"]);
}

/// 测试 `ps --help t` (threads 的简写)
#[test]
fn test_help_t() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_t", &["--help", "t"]);
}

/// 测试 `ps --help m` (misc 的简写)
#[test]
fn test_help_m() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_m", &["--help", "m"]);
}

/// 测试 `ps --help a` (all 的简写)
#[test]
fn test_help_a() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_help_a", &["--help", "a"]);
}
