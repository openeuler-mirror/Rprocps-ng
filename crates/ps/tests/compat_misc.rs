//! ps 杂项选项兼容性测试
//!
//! 测试各种辅助功能选项的兼容性，包括排序、头部控制、列宽控制等。
//!
//! _Requirements: 6.1-6.12_

use compat_test::Comparator;

/// 测试 `ps -c` (显示调度类)
#[test]
fn test_c() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_c", &["-c"]);
}

/// 测试 `ps --sort pid` (按 PID 升序排序)
#[test]
fn test_sort_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_sort_pid", &["--sort", "pid"]);
}

/// 测试 `ps --sort -pid` (按 PID 降序排序)
#[test]
fn test_sort_minus_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_sort_minus_pid", &["--sort", "-pid"]);
}

/// 测试 `ps -S` (累积时间)
#[test]
fn test_s_upper() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_s_upper", &["-S"]);
}

/// 测试 `ps --cumulative` (累积时间)
#[test]
fn test_cumulative() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_cumulative", &["--cumulative"]);
}

/// 测试 `ps --no-headers` (不显示头部)
#[test]
fn test_no_headers() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_no_headers", &["--no-headers"]);
}

/// 测试 `ps --headers` (重复显示头部)
#[test]
fn test_headers() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_headers", &["--headers"]);
}

/// 测试 `ps --cols 80` (设置列宽为 80)
#[test]
fn test_cols() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_cols", &["--cols", "80"]);
}

/// 测试 `ps --columns 80` (设置列宽为 80)
#[test]
fn test_columns() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_columns", &["--columns", "80"]);
}

/// 测试 `ps --width 80` (设置列宽为 80)
#[test]
fn test_width() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_width", &["--width", "80"]);
}

/// 测试 `ps -w` (宽输出)
#[test]
fn test_w() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_w", &["-w"]);
}

/// 测试 `ps -ww` (无限宽输出)
#[test]
fn test_ww() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stdout("test_ww", &["-ww"]);
}
