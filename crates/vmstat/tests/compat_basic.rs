use compat_test::Comparator;

#[test]
fn test_vmstat_default() {
    let mut comparator = Comparator::new("vmstat");
    // vmstat 默认输出包含实时数据，使用 compare_exit_code 验证基本功能
    comparator.compare_exit_code("test_vmstat_default", &[]);
}

#[test]
fn test_vmstat_help() {
    let mut comparator = Comparator::new("vmstat");
    comparator.compare_exit_code("test_vmstat_help", &["-h"]);
}

#[test]
fn test_vmstat_version() {
    let mut comparator = Comparator::new("vmstat");
    comparator.compare_exit_code("test_vmstat_version", &["-V"]);
}

#[test]
fn test_vmstat_stats() {
    let mut comparator = Comparator::new("vmstat");
    // -s 输出内存统计摘要，数据相对稳定，但仍建议先比对退出码
    comparator.compare_exit_code("test_vmstat_stats", &["-s"]);
}

#[test]
fn test_vmstat_forks() {
    let mut comparator = Comparator::new("vmstat");
    comparator.compare_exit_code("test_vmstat_forks", &["-f"]);
}
