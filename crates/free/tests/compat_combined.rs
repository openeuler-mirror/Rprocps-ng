//! free 组合选项兼容性测试

use compat_test::Comparator;

/// 测试 -m -w 组合选项
/// MiB 单位 + 宽输出
#[test]
fn test_mebi_wide() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_mebi_wide", &["-m", "-w"]);
}

/// 测试 -m -t 组合选项
/// MiB 单位 + 总计行
#[test]
fn test_mebi_total() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_mebi_total", &["-m", "-t"]);
}

/// 测试 -m -w -t 组合选项
/// MiB 单位 + 宽输出 + 总计行
#[test]
fn test_mebi_wide_total() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_mebi_wide_total", &["-m", "-w", "-t"]);
}

/// 测试 -h -w 组合选项
/// 人类可读格式 + 宽输出
#[test]
fn test_human_wide() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_human_wide", &["-h", "-w"]);
}

/// 测试 --si -h 组合选项
/// SI 单位 + 人类可读格式
#[test]
fn test_si_human() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_si_human", &["--si", "-h"]);
}

/// 测试 -l -t 组合选项
/// Low/High 内存 + 总计行
#[test]
fn test_lohi_total() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_lohi_total", &["-l", "-t"]);
}

/// 测试 -g -w -t -l 组合选项
/// GiB 单位 + 宽输出 + 总计行 + Low/High 内存
#[test]
fn test_gibi_wide_total_lohi() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_gibi_wide_total_lohi", &["-g", "-w", "-t", "-l"]);
}

/// 测试 -L -m 组合选项
/// 单行输出 + MiB 单位
#[test]
fn test_line_mebi() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_line_mebi", &["-L", "-m"]);
}
