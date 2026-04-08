//! pidof -s/--single-shot 选项兼容性测试
//!
//! 验证单一结果选项与系统原生 pidof 一致。
//! -s 选项仅返回一个 PID，即使有多个匹配的进程。
//!
//! _Requirements: 3.1, 3.2, 3.3_

use compat_test::Comparator;

/// 测试 -s 短选项
#[test]
fn test_single_shot_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_single_shot_short", &["-s", "bash"]);
}

/// 测试 --single-shot 长选项
#[test]
fn test_single_shot_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_single_shot_long", &["--single-shot", "bash"]);
}

/// 测试 -s 选项不提供程序名
#[test]
fn test_single_shot_no_program() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_single_shot_no_program", &["-s"]);
}
