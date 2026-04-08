//! sysctl 错误处理选项兼容性测试
//!
//! 测试 sysctl 的错误处理选项（-e/--ignore 和 -q/--quiet）与系统 sysctl 的兼容性。
//! 包括忽略错误、静默模式以及两者组合的测试。

use compat_test::Comparator;

/// 测试 -e 选项处理不存在的参数
///
/// 验证使用 -e 选项时，不存在的参数会被忽略，
/// 不会导致程序退出，行为与系统 sysctl 一致。
#[test]
fn test_ignore_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_nonexistent_param",
        &["-e", "nonexistent.parameter"],
    );
}

/// 测试 --ignore 选项处理不存在的参数
///
/// 验证使用 --ignore 长选项时，不存在的参数会被忽略，
/// 行为与系统 sysctl 一致。
#[test]
fn test_ignore_long_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_long_nonexistent_param",
        &["--ignore", "nonexistent.parameter"],
    );
}

/// 测试 -e 选项处理部分参数不存在
///
/// 验证使用 -e 选项时，如果部分参数不存在，
/// 只显示存在的参数，忽略不存在的参数。
#[test]
fn test_ignore_partial_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_partial_nonexistent",
        &[
            "-e",
            "kernel.ostype",
            "nonexistent.param",
            "kernel.osrelease",
        ],
    );
}

/// 测试 -e 选项处理多个不存在的参数
///
/// 验证使用 -e 选项时，多个不存在的参数都会被忽略。
#[test]
fn test_ignore_multiple_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_multiple_nonexistent",
        &[
            "-e",
            "nonexistent.param1",
            "nonexistent.param2",
            "nonexistent.param3",
        ],
    );
}

/// 测试 -q 选项的正常操作
///
/// 验证使用 -q 选项时，正常操作不输出任何内容，
/// 行为与系统 sysctl 一致。
#[test]
fn test_quiet_normal_operation() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_quiet_normal_operation", &["-q", "kernel.ostype"]);
}

/// 测试 --quiet 选项的正常操作
///
/// 验证使用 --quiet 长选项时，正常操作不输出任何内容。
#[test]
fn test_quiet_long_normal_operation() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_quiet_long_normal_operation",
        &["--quiet", "kernel.ostype"],
    );
}

/// 测试 -q 选项处理多个参数
///
/// 验证使用 -q 选项时，查询多个参数也不输出任何内容。
#[test]
fn test_quiet_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_quiet_multiple_params",
        &["-q", "kernel.ostype", "kernel.osrelease"],
    );
}

/// 测试 -q 选项的错误操作
///
/// 验证使用 -q 选项时，错误操作也不输出错误信息，
/// 但退出码应该反映错误状态。
#[test]
fn test_quiet_error_operation() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_quiet_error_operation",
        &["-q", "nonexistent.parameter"],
    );
}

/// 测试 -q 选项处理多个不存在的参数
///
/// 验证使用 -q 选项时，多个不存在的参数也不输出错误信息。
#[test]
fn test_quiet_multiple_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_quiet_multiple_errors",
        &["-q", "nonexistent.param1", "nonexistent.param2"],
    );
}

/// 测试 -e 和 -q 组合（正常参数）
///
/// 验证同时使用 -e 和 -q 选项时，正常参数不输出任何内容。
#[test]
fn test_ignore_quiet_normal() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_ignore_quiet_normal", &["-e", "-q", "kernel.ostype"]);
}

/// 测试 -e 和 -q 组合（不存在的参数）
///
/// 验证同时使用 -e 和 -q 选项时，不存在的参数既被忽略又不输出。
#[test]
fn test_ignore_quiet_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_quiet_nonexistent",
        &["-e", "-q", "nonexistent.parameter"],
    );
}

/// 测试 -e 和 -q 组合（混合参数）
///
/// 验证同时使用 -e 和 -q 选项时，
/// 存在的参数和不存在的参数都不输出任何内容。
#[test]
fn test_ignore_quiet_mixed() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_quiet_mixed",
        &[
            "-e",
            "-q",
            "kernel.ostype",
            "nonexistent.param",
            "kernel.osrelease",
        ],
    );
}

/// 测试 -q 和 -e 组合（选项顺序相反）
///
/// 验证 -q 和 -e 选项的顺序不影响行为。
#[test]
fn test_quiet_ignore_order() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_quiet_ignore_order",
        &[
            "-q",
            "-e",
            "kernel.ostype",
            "nonexistent.param",
            "kernel.osrelease",
        ],
    );
}

/// 测试 --ignore 和 --quiet 组合（长选项）
///
/// 验证使用长选项形式时，-e 和 -q 的组合行为一致。
#[test]
fn test_ignore_quiet_long_options() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_quiet_long_options",
        &["--ignore", "--quiet", "kernel.ostype", "nonexistent.param"],
    );
}

/// 测试 -e 选项与模式匹配
///
/// 验证 -e 选项与模式匹配结合使用时，
/// 不匹配任何参数的模式会被忽略。
#[test]
fn test_ignore_with_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_ignore_with_pattern", &["-e", "nonexistent.*"]);
}

/// 测试 -q 选项与模式匹配
///
/// 验证 -q 选项与模式匹配结合使用时，
/// 匹配的参数不输出任何内容。
#[test]
fn test_quiet_with_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_quiet_with_pattern", &["-q", "kernel.os*"]);
}

/// 测试 -e -q 组合与模式匹配
///
/// 验证 -e 和 -q 选项与模式匹配结合使用时的行为。
#[test]
fn test_ignore_quiet_with_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_ignore_quiet_with_pattern",
        &["-e", "-q", "kernel.os*", "nonexistent.*"],
    );
}
