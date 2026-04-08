//! pidof 多程序名查找兼容性测试
//!
//! 验证同时查找多个程序名的功能与系统原生 pidof 一致。
//!
//! _Requirements: 11.1, 11.2_

use compat_test::Comparator;

/// 测试同时查找 bash 和 sh
#[test]
fn test_multi_bash_sh() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_multi_bash_sh", &["bash", "sh"]);
}

/// 测试同时查找 init 和 systemd
#[test]
fn test_multi_init_systemd() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_multi_init_systemd", &["init", "systemd"]);
}
