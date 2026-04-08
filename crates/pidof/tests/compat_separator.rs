//! pidof -S/--separator 选项兼容性测试
//!
//! 验证分隔符选项与系统原生 pidof 一致。
//! -S 选项用于自定义输出分隔符，默认为空格。
//!
//! _Requirements: 10.1, 10.2, 10.3, 10.4_

use compat_test::Comparator;

/// 测试 -S 短选项使用逗号分隔
#[test]
fn test_separator_short() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_separator_short", &["-S", ",", "bash"]);
}

/// 测试 --separator 长选项使用逗号分隔
#[test]
fn test_separator_long() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_separator_long", &["--separator", ",", "bash"]);
}

/// 测试 -S 选项缺少参数
#[test]
fn test_separator_missing() {
    let mut comparator = Comparator::new("pidof");
    // 使用 compare_stdout 因为 stderr 可能包含路径差异
    comparator.compare_stdout("test_separator_missing", &["-S"]);
}

/// 测试 -S 选项使用换行符分隔
#[test]
fn test_separator_newline() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_separator_newline", &["-S", "\n", "bash"]);
}
