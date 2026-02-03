//! 延迟选项兼容性测试
//!
//! 验证 tload 的延迟选项（-d/--delay）与系统 tload 命令的行为一致。
//! 测试包括短选项、长选项、无效值和缺失值等场景。
//!
//! 注意：由于 tload 是持续运行的工具，对于需要实际运行的测试，
//! 我们使用超时机制在指定时间后终止进程。

use compat_test::Comparator;
use std::time::Duration;

/// 测试 -d 短选项
///
/// 验证 -d 选项能够正确设置更新延迟时间。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_delay_short() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_delay_short",
        &["-d", "1"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试 --delay 长选项
///
/// 验证 --delay 选项能够正确设置更新延迟时间。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_delay_long() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_delay_long",
        &["--delay", "1"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试无效的延迟值
///
/// 验证当提供非数字的延迟值时，程序能够正确报错。
/// 这个测试不需要超时，因为程序会立即退出。
#[test]
fn test_delay_invalid_value() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_delay_invalid_value", &["-d", "abc"]);
}

/// 测试缺失延迟值
///
/// 验证当 -d 选项后不跟参数时，程序能够正确报错。
/// 这个测试不需要超时，因为程序会立即退出。
#[test]
fn test_delay_missing_value() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_delay_missing_value", &["-d"]);
}
