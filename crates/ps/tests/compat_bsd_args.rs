//! ps BSD 风格带参数选项兼容性测试
//!
//! 测试 BSD 风格带参数选项的兼容性：`k pid`, `k-pid`, `p1`, `tpts/0`, `Uroot`, `opid,comm`
//!
//! 注意：BSD 风格选项不带连字符前缀，参数直接跟在选项后面。
//! 由于输出包含动态数据（PID、进程状态、进程列表），测试使用 compare_header
//! 来验证退出码和表头格式的兼容性。
//!
//! _Requirements: 8.1-8.6_

use compat_test::Comparator;

/// 测试 `ps k pid` - 按 PID 升序排序
///
/// _Requirements: 8.1_
#[test]
fn test_bsd_k_pid() {
    let mut comparator = Comparator::new("ps");
    // ps k pid 的输出包含动态进程列表，只比较表头格式
    comparator.compare_header("test_bsd_k_pid", &["k", "pid"]);
}

/// 测试 `ps k-pid` - 按 PID 降序排序
///
/// _Requirements: 8.2_
#[test]
fn test_bsd_k_minus_pid() {
    let mut comparator = Comparator::new("ps");
    // ps k-pid 的输出包含动态进程列表，只比较表头格式
    comparator.compare_header("test_bsd_k_minus_pid", &["k-pid"]);
}

/// 测试 `ps p1` - 选择 PID 1 的进程
///
/// _Requirements: 8.3_
#[test]
fn test_bsd_p1() {
    let mut comparator = Comparator::new("ps");
    // ps p1 的输出包含动态进程数据，只比较表头格式
    comparator.compare_header("test_bsd_p1", &["p1"]);
}

/// 测试 `ps tpts/0` - 选择终端 pts/0 的进程
///
/// _Requirements: 8.4_
#[test]
fn test_bsd_t_pts0() {
    let mut comparator = Comparator::new("ps");
    // ps tpts/0 的输出包含动态进程列表，只比较表头格式
    comparator.compare_header("test_bsd_t_pts0", &["tpts/0"]);
}

/// 测试 `ps Uroot` - 选择 root 用户的进程
///
/// _Requirements: 8.5_
#[test]
fn test_bsd_u_root() {
    let mut comparator = Comparator::new("ps");
    // ps Uroot 的输出包含动态进程列表，只比较表头格式
    comparator.compare_header("test_bsd_u_root", &["Uroot"]);
}

/// 测试 `ps opid,comm` - 自定义输出格式（PID 和命令名）
///
/// _Requirements: 8.6_
#[test]
fn test_bsd_o_pid_comm() {
    let mut comparator = Comparator::new("ps");
    // ps opid,comm 的输出包含动态进程列表，只比较表头格式
    comparator.compare_header("test_bsd_o_pid_comm", &["opid,comm"]);
}
