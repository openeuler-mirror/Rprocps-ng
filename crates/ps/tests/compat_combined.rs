//! ps 常用组合选项兼容性测试
//!
//! 测试常用选项组合：`aux`, `-ef`, `-eF`, `-elf`, `axu`, `lax`, `-Af`, `-Al`, `-AF`,
//! `auxf`, `auxww`, `-ef --forest`
//!
//! ## API 选择说明
//!
//! 这些测试使用 `compare_header`，因为输出包含动态数据（PID、进程列表、CPU/内存使用率等）。
//! 我们验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出内容。

use compat_test::Comparator;

/// 测试 `ps aux` - BSD 风格显示所有用户的所有进程
#[test]
fn test_aux() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_aux", &["aux"]);
}

/// 测试 `ps -ef` - UNIX 风格显示所有进程的完整格式
#[test]
fn test_ef() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_ef", &["-ef"]);
}

/// 测试 `ps -eF` - UNIX 风格显示所有进程的额外完整格式
#[test]
fn test_e_upper_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_e_upper_f", &["-eF"]);
}

/// 测试 `ps -elf` - UNIX 风格显示所有进程的长格式
#[test]
fn test_elf() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_elf", &["-elf"]);
}

/// 测试 `ps axu` - BSD 风格显示所有进程（与 aux 相同）
#[test]
fn test_axu() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_axu", &["axu"]);
}

/// 测试 `ps lax` - BSD 风格长格式显示所有进程
#[test]
fn test_lax() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_lax", &["lax"]);
}

/// 测试 `ps -Af` - UNIX 风格显示所有进程的完整格式
#[test]
fn test_upper_a_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_upper_a_f", &["-Af"]);
}

/// 测试 `ps -Al` - UNIX 风格显示所有进程的长格式
#[test]
fn test_upper_a_l() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_upper_a_l", &["-Al"]);
}

/// 测试 `ps -l -p 1` - UNIX 风格长格式显示 PID 1（验证 formatting）
#[test]
fn test_l_pid1() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_l_pid1", &["-l", "-p", "1"]);
}

/// 测试 `ps -AF` - UNIX 风格显示所有进程的额外完整格式
#[test]
fn test_upper_a_upper_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_upper_a_upper_f", &["-AF"]);
}

/// 测试 `ps auxf` - BSD 风格显示所有进程的森林格式（进程树）
#[test]
fn test_auxf() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_auxf", &["auxf"]);
}

/// 测试 `ps auxww` - BSD 风格显示所有进程的无限宽输出
#[test]
fn test_auxww() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_auxww", &["auxww"]);
}

/// 测试 `ps -ef --forest` - UNIX 风格显示所有进程的森林格式（进程树）
#[test]
fn test_ef_forest() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_ef_forest", &["-ef", "--forest"]);
}
