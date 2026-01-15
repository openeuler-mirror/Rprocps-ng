//! ps 输出格式选项兼容性测试
//!
//! 测试输出格式选项的兼容性：`-F`, `-f`, `-H`, `-j`, `-l`, `-o`, `--format`, `-O`
//!
//! 注意：这些选项的输出包含动态数据（PID、进程列表），因此使用 compare_stdout
//! 来验证退出码和错误输出的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 4.1-4.8_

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
