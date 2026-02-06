//! 缩放选项兼容性测试
//!
//! 验证 tload 的缩放选项（-s/--scale）与系统 tload 命令的行为一致。
//! 测试包括短选项、长选项、无效值和缺失值的场景。
//!
//! 注意：由于 tload 是持续运行的工具，对于需要实际运行的测试，
//! 我们使用超时机制在指定时间后终止进程。

use compat_test::Comparator;
use std::time::Duration;

/// 测试 -s 短选项（缩放值为 2）
///
/// 验证 -s 选项能够正确设置垂直缩放因子。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_scale_short() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_scale_short",
        &["-s", "2"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试 -s 短选项（缩放值为 5）
///
/// 验证 -s 选项支持不同的缩放值。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_scale_short_5() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_scale_short_5",
        &["-s", "5"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试 --scale 长选项（缩放值为 2）
///
/// 验证 --scale 选项能够正确设置垂直缩放因子。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_scale_long() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_scale_long",
        &["--scale", "2"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试 --scale 长选项（缩放值为 5）
///
/// 验证 --scale 选项支持不同的缩放值。
/// 使用 2 秒超时以避免测试无限运行。
#[test]
fn test_scale_long_5() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all_with_timeout(
        "test_scale_long_5",
        &["--scale", "5"],
        Some(Duration::from_secs(2)),
    );
}

/// 测试无效的缩放值（非数字）
///
/// 验证当提供非数字的缩放值时，系统返回错误并以非零退出码退出。
/// 这个测试不需要超时，因为程序会立即退出。
#[test]
fn test_scale_invalid_value() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_scale_invalid_value", &["-s", "xyz"]);
}

/// 测试缺失缩放值
///
/// 验证当 -s 选项后不跟参数时，系统返回错误并以非零退出码退出。
/// 这个测试不需要超时，因为程序会立即退出。
#[test]
fn test_scale_missing_value() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_scale_missing_value", &["-s"]);
}
