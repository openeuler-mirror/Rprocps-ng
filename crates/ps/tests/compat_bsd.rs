//! ps BSD 风格选项兼容性测试
//!
//! 测试 BSD 风格选项：`a`, `x`, `r`, `u`, `f`, `j`, `l`, `s`, `v`, `H`, `c`, `e`, `n`, `m`, `L`, `T`, `w`, `ww`
//!
//! ## API 选择说明
//!
//! - 大部分测试使用 `compare_header`，因为输出包含动态数据（PID、进程状态、进程列表）
//! - `L` 选项测试使用 `compare_header`，因为它输出静态的格式说明符列表
//!
//! 注意：BSD 风格选项不带连字符前缀。

use compat_test::Comparator;

/// 测试 `ps a` - 显示所有与终端关联的进程
#[test]
fn test_bsd_a() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_a", &["a"]);
}

/// 测试 `ps x` - 显示没有控制终端的进程
#[test]
fn test_bsd_x() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_x", &["x"]);
}

/// 测试 `ps r` - 只显示运行中的进程
#[test]
fn test_bsd_r() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_r", &["r"]);
}

/// 测试 `ps u` - 用户格式输出
#[test]
fn test_bsd_u() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_u", &["u"]);
}

/// 测试 `ps f` - 显示进程树（森林格式）
#[test]
fn test_bsd_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_f", &["f"]);
}

/// 测试 `ps j` - BSD 作业控制格式
#[test]
fn test_bsd_j() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_j", &["j"]);
}

/// 测试 `ps l` - BSD 长格式
#[test]
fn test_bsd_l() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_l", &["l"]);
}

/// 测试 `ps s` - 信号格式
#[test]
fn test_bsd_s() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_s", &["s"]);
}

/// 测试 `ps v` - 虚拟内存格式
#[test]
fn test_bsd_v() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_v", &["v"]);
}

/// 测试 `ps H` - 显示线程（BSD 风格）
#[test]
fn test_bsd_h_upper() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_h_upper", &["H"]);
}

/// 测试 `ps c` - 显示真实命令名
#[test]
fn test_bsd_c() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_c", &["c"]);
}

/// 测试 `ps e` - 显示环境变量
#[test]
fn test_bsd_e() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_e", &["e"]);
}

/// 测试 `ps n` - 数字输出（用户和组显示为数字）
#[test]
fn test_bsd_n() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_n", &["n"]);
}

/// 测试 `ps m` - 显示线程（在进程后显示）
#[test]
fn test_bsd_m() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_m", &["m"]);
}

/// 测试 `ps L` - 列出所有格式说明符
///
/// 使用 `compare_header` 因为输出是静态内容（格式说明符列表）
#[test]
fn test_bsd_l_upper() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_l_upper", &["L"]);
}

/// 测试 `ps T` - 显示与当前终端关联的所有进程
#[test]
fn test_bsd_t_upper() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_t_upper", &["T"]);
}

/// 测试 `ps w` - 宽输出
#[test]
fn test_bsd_w() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_w", &["w"]);
}

/// 测试 `ps ww` - 无限宽输出
#[test]
fn test_bsd_ww() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_bsd_ww", &["ww"]);
}
