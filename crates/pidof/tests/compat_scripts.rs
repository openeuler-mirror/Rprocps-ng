//! pidof -x 选项兼容性测试
//!
//! 验证脚本匹配选项与系统原生 pidof 一致。
//! -x 选项同时匹配运行指定脚本的 shell 进程。
//!
//! _Requirements: 7.1, 7.2_

use compat_test::Comparator;

/// 测试 -x 短选项基本功能
#[test]
fn test_scripts_basic() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_scripts_basic", &["-x", "bash"]);
}

/// 测试 -x 与 -s 选项组合
#[test]
fn test_scripts_with_single_shot() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_scripts_with_single_shot", &["-x", "-s", "bash"]);
}

/// 测试 -x 与 -c 选项组合
#[test]
fn test_scripts_with_check_root() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_scripts_with_check_root", &["-x", "-c", "bash"]);
}

/// 测试 -x 与 -q 选项组合
#[test]
fn test_scripts_with_quiet() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_scripts_with_quiet", &["-x", "-q", "bash"]);
}

/// 测试 -x 与 -w 选项组合
#[test]
fn test_scripts_with_workers() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_scripts_with_workers", &["-x", "-w", "bash"]);
}

/// 测试 -x 查找不存在的脚本
#[test]
fn test_scripts_nonexistent() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header(
        "test_scripts_nonexistent",
        &["-x", "nonexistent_script_xyz_12345.sh"],
    );
}
