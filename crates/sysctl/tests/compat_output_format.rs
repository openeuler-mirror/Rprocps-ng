//! sysctl 输出格式选项兼容性测试
//!
//! 测试 sysctl 的输出格式选项与系统 sysctl 的兼容性。
//! 包括 -n/--values（仅显示值）、-N/--names（仅显示名称）、-b/--binary（二进制输出）选项的测试。

use compat_test::Comparator;

// ==================== -n/--values 选项测试 ====================

/// 测试 -n 选项读取单个参数
///
/// 验证使用 -n 选项读取单个参数时，仅输出参数值（不包含参数名）。
#[test]
fn test_values_short_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_short_single_param", &["-n", "kernel.ostype"]);
}

/// 测试 --values 选项读取单个参数
///
/// 验证使用 --values 选项读取单个参数时，仅输出参数值（不包含参数名）。
#[test]
fn test_values_long_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_values_long_single_param",
        &["--values", "kernel.ostype"],
    );
}

/// 测试 -n 选项读取多个参数
///
/// 验证使用 -n 选项读取多个参数时，仅输出参数值（每行一个值）。
#[test]
fn test_values_short_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_values_short_multiple_params",
        &["-n", "kernel.ostype", "kernel.osrelease", "kernel.hostname"],
    );
}

/// 测试 --values 选项读取多个参数
///
/// 验证使用 --values 选项读取多个参数时，仅输出参数值（每行一个值）。
#[test]
fn test_values_long_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_values_long_multiple_params",
        &[
            "--values",
            "kernel.ostype",
            "kernel.osrelease",
            "kernel.hostname",
        ],
    );
}

/// 测试 -n 选项与 -a 组合
///
/// 验证使用 -n 和 -a 选项组合时，显示所有参数的值（不包含参数名）。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_values_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_values_with_all", &["-a", "-n"]);
}

/// 测试 -n 选项读取包含空格的值
///
/// 验证使用 -n 选项读取包含空格的参数值时的输出格式。
#[test]
fn test_values_with_spaces() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_with_spaces", &["-n", "kernel.version"]);
}

/// 测试 -n 选项读取不存在的参数
///
/// 验证使用 -n 选项读取不存在的参数时的错误处理。
#[test]
fn test_values_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_values_nonexistent_param",
        &["-n", "kernel.nonexistent"],
    );
}

/// 测试 -n 选项与 -e 组合读取不存在的参数
///
/// 验证使用 -n 和 -e 选项组合时，忽略不存在参数的错误。
#[test]
fn test_values_with_ignore_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_values_with_ignore_nonexistent",
        &[
            "-n",
            "-e",
            "kernel.ostype",
            "kernel.nonexistent",
            "kernel.osrelease",
        ],
    );
}

// ==================== -N/--names 选项测试 ====================

/// 测试 -N 选项读取单个参数
///
/// 验证使用 -N 选项读取单个参数时，仅输出参数名（不包含参数值）。
#[test]
fn test_names_short_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_names_short_single_param", &["-N", "kernel.ostype"]);
}

/// 测试 --names 选项读取单个参数
///
/// 验证使用 --names 选项读取单个参数时，仅输出参数名（不包含参数值）。
#[test]
fn test_names_long_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_long_single_param",
        &["--names", "kernel.ostype"],
    );
}

/// 测试 -N 选项读取多个参数
///
/// 验证使用 -N 选项读取多个参数时，仅输出参数名（每行一个名称）。
#[test]
fn test_names_short_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_short_multiple_params",
        &["-N", "kernel.ostype", "kernel.osrelease", "kernel.hostname"],
    );
}

/// 测试 --names 选项读取多个参数
///
/// 验证使用 --names 选项读取多个参数时，仅输出参数名（每行一个名称）。
#[test]
fn test_names_long_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_long_multiple_params",
        &[
            "--names",
            "kernel.ostype",
            "kernel.osrelease",
            "kernel.hostname",
        ],
    );
}

/// 测试 -N 选项与 -a 组合
///
/// 验证使用 -N 和 -a 选项组合时，显示所有参数的名称（不包含参数值）。
#[test]
fn test_names_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_names_with_all", &["-a", "-N"]);
}

/// 测试 -N 选项读取不存在的参数
///
/// 验证使用 -N 选项读取不存在的参数时的错误处理。
#[test]
fn test_names_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_nonexistent_param",
        &["-N", "kernel.nonexistent"],
    );
}

/// 测试 -N 选项与 -e 组合读取不存在的参数
///
/// 验证使用 -N 和 -e 选项组合时，忽略不存在参数的错误。
#[test]
fn test_names_with_ignore_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_with_ignore_nonexistent",
        &[
            "-N",
            "-e",
            "kernel.ostype",
            "kernel.nonexistent",
            "kernel.osrelease",
        ],
    );
}

/// 测试 -N 选项使用斜杠分隔符
///
/// 验证使用 -N 选项读取使用斜杠分隔符的参数名时的输出格式。
#[test]
fn test_names_with_slash_separator() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_names_with_slash_separator", &["-N", "kernel/ostype"]);
}

// ==================== -b/--binary 选项测试 ====================

/// 测试 -b 选项读取单个参数
///
/// 验证使用 -b 选项读取单个参数时，输出不包含换行符。
#[test]
fn test_binary_short_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_short_single_param", &["-b", "kernel.ostype"]);
}

/// 测试 --binary 选项读取单个参数
///
/// 验证使用 --binary 选项读取单个参数时，输出不包含换行符。
#[test]
fn test_binary_long_single_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_binary_long_single_param",
        &["--binary", "kernel.ostype"],
    );
}

/// 测试 -b 选项读取多个参数
///
/// 验证使用 -b 选项读取多个参数时，所有值连续输出（不包含换行符）。
#[test]
fn test_binary_short_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_binary_short_multiple_params",
        &["-b", "kernel.ostype", "kernel.osrelease"],
    );
}

/// 测试 --binary 选项读取多个参数
///
/// 验证使用 --binary 选项读取多个参数时，所有值连续输出（不包含换行符）。
#[test]
fn test_binary_long_multiple_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_binary_long_multiple_params",
        &["--binary", "kernel.ostype", "kernel.osrelease"],
    );
}

/// 测试 -b 选项读取包含空格的值
///
/// 验证使用 -b 选项读取包含空格的参数值时的输出格式。
#[test]
fn test_binary_with_spaces() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_with_spaces", &["-b", "kernel.version"]);
}

/// 测试 -b 选项读取不存在的参数
///
/// 验证使用 -b 选项读取不存在的参数时的错误处理。
#[test]
fn test_binary_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_binary_nonexistent_param",
        &["-b", "kernel.nonexistent"],
    );
}

/// 测试 -b 选项与 -e 组合读取不存在的参数
///
/// 验证使用 -b 和 -e 选项组合时，忽略不存在参数的错误。
#[test]
fn test_binary_with_ignore_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_binary_with_ignore_nonexistent",
        &["-b", "-e", "kernel.ostype", "kernel.nonexistent"],
    );
}

// ==================== 特殊字符和边界情况测试 ====================

/// 测试 -n 选项读取包含特殊字符的参数
///
/// 验证使用 -n 选项读取包含特殊字符（如制表符、换行符）的参数值时的输出格式。
#[test]
fn test_values_with_special_chars() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_with_special_chars", &["-n", "kernel.hostname"]);
}

/// 测试 -N 选项读取包含点号的参数名
///
/// 验证使用 -N 选项读取多级嵌套的参数名时的输出格式。
#[test]
fn test_names_with_nested_params() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_with_nested_params",
        &["-N", "net.ipv4.ip_forward", "net.ipv4.tcp_syncookies"],
    );
}

/// 测试 -b 选项读取数值参数
///
/// 验证使用 -b 选项读取数值类型的参数时的输出格式。
#[test]
fn test_binary_with_numeric_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_with_numeric_value", &["-b", "kernel.pid_max"]);
}

/// 测试 -n 选项读取空值参数
///
/// 验证使用 -n 选项读取空值参数时的输出格式。
#[test]
fn test_values_with_empty_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_with_empty_value", &["-n", "kernel.hotplug"]);
}

/// 测试 -N 选项读取混合分隔符的参数
///
/// 验证使用 -N 选项读取同时包含点号和斜杠分隔符的参数时的输出格式。
#[test]
fn test_names_with_mixed_separators() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_names_with_mixed_separators",
        &["-N", "kernel.ostype", "kernel/osrelease"],
    );
}

// ==================== 输出格式选项组合测试 ====================

/// 测试 -n 和 -q 组合
///
/// 验证使用 -n 和 -q 选项组合时的输出格式（静默模式下仅显示值）。
#[test]
fn test_values_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_with_quiet", &["-n", "-q", "kernel.ostype"]);
}

/// 测试 -N 和 -q 组合
///
/// 验证使用 -N 和 -q 选项组合时的输出格式（静默模式下仅显示名称）。
#[test]
fn test_names_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_names_with_quiet", &["-N", "-q", "kernel.ostype"]);
}

/// 测试 -b 和 -q 组合
///
/// 验证使用 -b 和 -q 选项组合时的输出格式（静默模式下的二进制输出）。
#[test]
fn test_binary_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_with_quiet", &["-b", "-q", "kernel.ostype"]);
}
