//! ps 输出格式选项兼容性测试
//!
//! 测试输出格式选项：`-F`, `-f`, `-H`, `-j`, `-l`, `-o`, `--format`, `-O`
//!
//! ## API 选择说明
//!
//! 这些测试使用 `compare_header`，因为输出包含动态数据（PID、进程列表）。
//! 我们验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出内容。

use compat_test::Comparator;

/// 测试 `ps -F` - 额外完整格式
#[test]
fn test_format_extra_full() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_extra_full", &["-F"]);
}

/// 测试 `ps -f` - 完整格式
#[test]
fn test_format_full() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_full", &["-f"]);
}

/// 测试 `ps -H` - 显示进程层次结构
#[test]
fn test_format_hierarchy() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_hierarchy", &["-H"]);
}

/// 测试 `ps -j` - 作业格式
#[test]
fn test_format_jobs() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_jobs", &["-j"]);
}

/// 测试 `ps -l` - 长格式
#[test]
fn test_format_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_long", &["-l"]);
}

/// 测试 `ps -o pid,comm` - 自定义输出格式
#[test]
fn test_format_custom() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_custom", &["-o", "pid,comm"]);
}

/// 测试 `ps --format pid,comm` - 自定义输出格式（长选项）
#[test]
fn test_format_custom_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_custom_long", &["--format", "pid,comm"]);
}

/// 测试 `ps -O pid` - 预加载输出格式
#[test]
fn test_format_preload() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_format_preload", &["-O", "pid"]);
}
