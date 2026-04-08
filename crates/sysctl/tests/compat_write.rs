//! sysctl 写入参数兼容性测试
//!
//! 测试 sysctl 写入内核参数的功能与系统 sysctl 的兼容性。
//! 所有写入测试都使用 --dry-run 选项以避免实际修改系统参数。

use compat_test::Comparator;

/// 测试 -w 选项写入单个参数
///
/// 验证使用 -w 选项写入单个参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_single_param_short() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_single_param_short",
        &["-w", "kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试 --write 选项写入单个参数
///
/// 验证使用 --write 选项写入单个参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_single_param_long() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_single_param_long",
        &["--write", "kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试写入多个参数
///
/// 验证一次写入多个参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_multiple_params",
        &[
            "-w",
            "kernel.hostname=testhost",
            "vm.swappiness=60",
            "net.ipv4.ip_forward=1",
            "--dry-run",
        ],
    );
}

/// 测试写入参数（不使用 -w 选项）
///
/// 验证直接写入参数（不显式使用 -w 选项）的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_without_flag() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_without_flag",
        &["kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试写入参数使用斜杠分隔符
///
/// 验证使用斜杠（/）作为分隔符写入参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_slash_separator() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_slash_separator",
        &["-w", "kernel/hostname=testhost", "--dry-run"],
    );
}

/// 测试写入参数使用空格分隔
///
/// 验证使用空格分隔参数名和值的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_space_separator() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_space_separator",
        &["-w", "kernel.hostname", "testhost", "--dry-run"],
    );
}

/// 测试写入数值参数
///
/// 验证写入数值类型参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_numeric_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_numeric_value",
        &["-w", "vm.swappiness=60", "--dry-run"],
    );
}

/// 测试写入布尔参数
///
/// 验证写入布尔类型参数（0/1）的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_boolean_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_boolean_value",
        &["-w", "net.ipv4.ip_forward=1", "--dry-run"],
    );
}

/// 测试写入字符串参数
///
/// 验证写入字符串类型参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_string_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_string_value",
        &["-w", "kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试写入包含空格的字符串参数
///
/// 验证写入包含空格的字符串参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_string_with_spaces() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_string_with_spaces",
        &["-w", "kernel.hostname=test host", "--dry-run"],
    );
}

/// 测试写入不存在的参数
///
/// 验证写入不存在的参数时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_nonexistent_param",
        &["-w", "kernel.nonexistent=value", "--dry-run"],
    );
}

/// 测试写入无效的参数值
///
/// 验证写入无效参数值时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_invalid_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_invalid_value",
        &["-w", "vm.swappiness=invalid", "--dry-run"],
    );
}

/// 测试写入超出范围的数值
///
/// 验证写入超出有效范围的数值时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_out_of_range_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_out_of_range_value",
        &["-w", "vm.swappiness=999999", "--dry-run"],
    );
}

/// 测试写入空值
///
/// 验证写入空值时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_empty_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_empty_value",
        &["-w", "kernel.hostname=", "--dry-run"],
    );
}

/// 测试写入缺少等号的参数
///
/// 验证写入缺少等号的参数时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_missing_equals() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_missing_equals",
        &["-w", "kernel.hostname", "--dry-run"],
    );
}

/// 测试写入只读参数
///
/// 验证写入只读参数时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_readonly_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_readonly_param",
        &["-w", "kernel.ostype=Linux", "--dry-run"],
    );
}

/// 测试写入部分失败的多个参数
///
/// 验证写入多个参数时部分失败的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_partial_failure() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_partial_failure",
        &[
            "-w",
            "kernel.hostname=testhost",
            "kernel.nonexistent=value",
            "vm.swappiness=60",
            "--dry-run",
        ],
    );
}

/// 测试写入参数使用 -q 选项
///
/// 验证使用 -q 选项静默写入参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_quiet",
        &["-w", "-q", "kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试写入参数使用 -e 选项
///
/// 验证使用 -e 选项忽略错误写入参数的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_ignore_errors",
        &[
            "-w",
            "-e",
            "kernel.hostname=testhost",
            "kernel.nonexistent=value",
            "--dry-run",
        ],
    );
}
