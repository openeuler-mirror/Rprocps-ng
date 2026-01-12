//! ps 基本选择选项兼容性测试
//!
//! 测试基本进程选择选项的兼容性：`-A`, `-e`, `-a`, `-d`, `-N`, `--deselect`, `-T`
//!
//! 注意：这些选项的输出包含动态数据（PID、进程列表），因此使用 compare_stderr
//! 来验证退出码和错误输出的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 2.1-2.7_

use compat_test::Comparator;

/// 测试 `ps -A` - 选择所有进程
#[test]
fn test_select_all_a() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_select_all_a", &["-A"]);
}

/// 测试 `ps -e` - 选择所有进程（与 -A 相同）
#[test]
fn test_select_all_e() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_select_all_e", &["-e"]);
}

/// 测试 `ps -a` - 选择除会话领导者和无终端进程外的所有进程
#[test]
fn test_select_except_session_leaders() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_select_except_session_leaders", &["-a"]);
}

/// 测试 `ps -d` - 选择除会话领导者外的所有进程
#[test]
fn test_select_except_session_leaders_d() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_select_except_session_leaders_d", &["-d"]);
}

/// 测试 `ps -N` - 反向选择（选择不匹配的进程）
#[test]
fn test_deselect_n() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_deselect_n", &["-N"]);
}

/// 测试 `ps --deselect` - 反向选择（与 -N 相同）
#[test]
fn test_deselect_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_deselect_long", &["--deselect"]);
}

/// 测试 `ps -T` - 选择与当前终端关联的所有进程
#[test]
fn test_select_this_terminal() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_stderr("test_select_this_terminal", &["-T"]);
}
