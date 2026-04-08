//! pidof 选项组合兼容性测试
//!
//! 验证多个选项组合使用时与系统原生 pidof 行为一致。
//! 测试各种选项的组合场景，确保选项之间不会产生冲突或意外行为。
//!
//! _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5, 12.6_

use compat_test::Comparator;

/// 测试 -s -q 组合（单一结果 + 静默模式）
#[test]
fn test_combined_single_quiet() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_combined_single_quiet", &["-s", "-q", "bash"]);
}

/// 测试 -s -c 组合（单一结果 + 根目录检查）
#[test]
fn test_combined_single_check_root() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_combined_single_check_root", &["-s", "-c", "bash"]);
}

/// 测试 -t -w 组合（线程 + 内核工作线程）
#[test]
fn test_combined_lightweight_workers() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_combined_lightweight_workers", &["-t", "-w", "bash"]);
}

/// 测试 -s -o 组合（单一结果 + 排除 PID）
#[test]
fn test_combined_single_omit() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_combined_single_omit", &["-s", "-o", &pid, "bash"]);
}

/// 测试 -S , -s 组合（分隔符 + 单一结果）
#[test]
fn test_combined_separator_single() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_combined_separator_single", &["-S", ",", "-s", "bash"]);
}

/// 测试所有布尔选项组合 -s -c -q -w -x -t
#[test]
fn test_combined_all_boolean() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header(
        "test_combined_all_boolean",
        &["-s", "-c", "-q", "-w", "-x", "-t", "bash"],
    );
}
