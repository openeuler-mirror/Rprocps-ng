//! pgrep 组合选项兼容性测试
//!
//! 测试多个选项组合使用时的兼容性
//!
//! _Requirements: 14_

use compat_test::Comparator;

// ============================================================================
// ============================================================================

/// 测试 -l -f 组合（显示进程名 + 完整命令行匹配）
#[test]
fn test_list_name_full() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_full", &["-l", "-f", "init"]);
}

/// 测试 -a -x 组合（显示完整命令行 + 精确匹配）
#[test]
fn test_list_full_exact() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_full_exact", &["-a", "-x", "init"]);
}

/// 测试 -c -u root 组合（计数 + 按 EUID 过滤）
#[test]
fn test_count_euid() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_count_euid", &["-c", "-u", "root", "init"]);
}

/// 测试 -l -n 组合（显示进程名 + 最新进程）
#[test]
fn test_list_name_newest() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_newest", &["-l", "-n", "init"]);
}

/// 测试 -l -o 组合（显示进程名 + 最早进程）
#[test]
fn test_list_name_oldest() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_oldest", &["-l", "-o", "init"]);
}

/// 测试 -f -i 组合（完整命令行匹配 + 忽略大小写）
#[test]
fn test_full_ignore_case() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_full_ignore_case", &["-f", "-i", "INIT"]);
}

/// 测试 -l -v -A 组合（显示进程名 + 反转匹配 + 排除祖先进程）
#[test]
fn test_list_name_inverse() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_inverse", &["-l", "-v", "-A", "init"]);
}

/// 测试 -c -f -u root 组合（计数 + 完整命令行匹配 + 按 EUID 过滤）
#[test]
fn test_count_full_euid() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_count_full_euid", &["-c", "-f", "-u", "root", "init"]);
}

/// 测试 -l -f -x 组合（显示进程名 + 完整命令行匹配 + 精确匹配）
#[test]
fn test_list_name_full_exact() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_full_exact", &["-l", "-f", "-x", "init"]);
}

/// 测试 -a -n -u root 组合（显示完整命令行 + 最新进程 + 按 EUID 过滤）
#[test]
fn test_list_full_newest_euid() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header(
        "test_list_full_newest_euid",
        &["-a", "-n", "-u", "root", "init"],
    );
}

/// 测试 -d , -l 组合（自定义分隔符 + 显示进程名）
#[test]
fn test_delimiter_list_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_delimiter_list_name", &["-d", ",", "-l", "init"]);
}

/// 测试 -w -l 组合（显示线程 TID + 显示进程名）
#[test]
fn test_lightweight_list_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_lightweight_list_name", &["-w", "-l", "init"]);
}

/// 测试 -l -A 组合（显示进程名 + 排除祖先进程）
#[test]
fn test_list_name_ignore_ancestors() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_ignore_ancestors", &["-l", "-A", "init"]);
}

/// 测试 -c -r S 组合（计数 + 按运行状态过滤）
#[test]
fn test_count_runstates() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_count_runstates", &["-c", "-r", "S", "init"]);
}
