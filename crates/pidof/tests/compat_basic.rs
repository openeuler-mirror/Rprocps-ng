//! pidof 基本查找兼容性测试
//!
//! 验证基本进程查找功能与系统原生 pidof 一致。
//!
//! _Requirements: 2.1, 2.2, 2.3, 2.4_

use compat_test::Comparator;

/// 测试查找 init 进程
#[test]
fn test_basic_init() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_basic_init", &["init"]);
}

/// 测试查找 systemd 进程
#[test]
fn test_basic_systemd() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_basic_systemd", &["systemd"]);
}

/// 测试查找 bash 进程
#[test]
fn test_basic_bash() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_basic_bash", &["bash"]);
}

/// 测试查找不存在的进程
#[test]
fn test_nonexistent_process() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header(
        "test_nonexistent_process",
        &["nonexistent_process_xyz_12345"],
    );
}
