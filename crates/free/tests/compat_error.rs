//! free 错误处理兼容性测试
//!
//! 测试互斥选项错误处理与系统原生 free 命令的兼容性。
//! 使用 compare_stderr 对比退出码和标准错误（stdout 为空）。
//!
//! 注意：不测试无效选项（如 --invalid），因为错误消息包含程序路径。

use compat_test::Comparator;

#[test]
fn test_mutually_exclusive_bytes_kibi() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_mutually_exclusive_bytes_kibi", &["-b", "-k"]);
}

#[test]
fn test_mutually_exclusive_mebi_gibi() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_mutually_exclusive_mebi_gibi", &["-m", "-g"]);
}

#[test]
fn test_mutually_exclusive_kilo_mega() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_mutually_exclusive_kilo_mega", &["--kilo", "--mega"]);
}

#[test]
fn test_mutually_exclusive_kibi_kilo() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_mutually_exclusive_kibi_kilo", &["-k", "--kilo"]);
}
