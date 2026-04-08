//! sysctl 错误场景兼容性测试
//!
//! 测试 sysctl 在各种错误场景下的行为与系统 sysctl 的兼容性。
//! 包括不存在的参数、无效的参数值、权限错误、无效的模式表达式、
//! 不存在的配置文件等错误场景。

use compat_test::Comparator;

/// 测试不存在的参数错误
///
/// 验证访问不存在的内核参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_nonexistent_parameter() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_nonexistent_parameter",
        &["kernel.nonexistent.parameter"],
    );
}

/// 测试多个不存在的参数错误
///
/// 验证访问多个不存在的内核参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_multiple_nonexistent_parameters() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_multiple_nonexistent_parameters",
        &[
            "nonexistent.param1",
            "nonexistent.param2",
            "nonexistent.param3",
        ],
    );
}

/// 测试不存在的命名空间错误
///
/// 验证访问不存在的命名空间时的错误处理与系统 sysctl 一致。
#[test]
fn test_nonexistent_namespace() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_nonexistent_namespace",
        &["nonexistent.namespace.param"],
    );
}

/// 测试混合存在和不存在的参数
///
/// 验证同时访问存在和不存在的参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_mixed_existent_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_mixed_existent_nonexistent",
        &[
            "kernel.ostype",
            "nonexistent.param",
            "kernel.osrelease",
            "another.nonexistent",
        ],
    );
}

/// 测试空参数名错误
///
/// 验证使用空参数名时的错误处理与系统 sysctl 一致。
#[test]
fn test_empty_parameter_name() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_empty_parameter_name", &[""]);
}

/// 测试无效的参数名格式（双点号）
///
/// 验证使用包含双点号的无效参数名时的错误处理与系统 sysctl 一致。
#[test]
fn test_invalid_parameter_double_dot() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_invalid_parameter_double_dot", &["kernel..invalid"]);
}

/// 测试无效的参数名格式（前导点号）
///
/// 验证使用前导点号的无效参数名时的错误处理与系统 sysctl 一致。
#[test]
fn test_invalid_parameter_leading_dot() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_invalid_parameter_leading_dot", &[".kernel.ostype"]);
}

/// 测试无效的参数名格式（尾随点号）
///
/// 验证使用尾随点号的无效参数名时的错误处理与系统 sysctl 一致。
#[test]
fn test_invalid_parameter_trailing_dot() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_invalid_parameter_trailing_dot", &["kernel.ostype."]);
}

/// 测试无效的参数名格式（特殊字符）
///
/// 验证使用包含特殊字符的无效参数名时的错误处理与系统 sysctl 一致。
#[test]
fn test_invalid_parameter_special_chars() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_invalid_parameter_special_chars",
        &["kernel.invalid@param"],
    );
}

/// 测试写入不存在的参数错误
///
/// 验证尝试写入不存在的参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_nonexistent_parameter() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_nonexistent_parameter",
        &["--dry-run", "-w", "nonexistent.param=value"],
    );
}

/// 测试写入无效的参数值格式（缺少等号）
///
/// 验证写入时缺少等号的错误处理与系统 sysctl 一致。
#[test]
fn test_write_missing_equals() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_missing_equals",
        &["--dry-run", "-w", "kernel.hostname"],
    );
}

/// 测试写入无效的参数值格式（空值）
///
/// 验证写入空值时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_empty_value() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_empty_value",
        &["--dry-run", "-w", "kernel.hostname="],
    );
}

/// 测试写入无效的参数值格式（空参数名）
///
/// 验证写入时参数名为空的错误处理与系统 sysctl 一致。
#[test]
fn test_write_empty_parameter() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_write_empty_parameter", &["--dry-run", "-w", "=value"]);
}

/// 测试写入只读参数错误
///
/// 验证尝试写入只读参数时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统。
#[test]
fn test_write_readonly_parameter() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_readonly_parameter",
        &["--dry-run", "-w", "kernel.ostype=invalid"],
    );
}

/// 测试加载不存在的配置文件错误
///
/// 验证加载不存在的配置文件时的错误处理与系统 sysctl 一致。
#[test]
fn test_load_nonexistent_file() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_nonexistent_file",
        &["--dry-run", "-p", "/nonexistent/config/file.conf"],
    );
}

/// 测试加载不存在的配置文件（使用 --file）
///
/// 验证使用 --file 选项加载不存在的配置文件时的错误处理与系统 sysctl 一致。
#[test]
fn test_load_nonexistent_file_long() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_nonexistent_file_long",
        &["--dry-run", "--load", "/nonexistent/config/file.conf"],
    );
}

/// 测试加载目录而非文件的错误
///
/// 验证尝试加载目录时的错误处理与系统 sysctl 一致。
#[test]
fn test_load_directory_error() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_directory_error",
        &["--dry-run", "-p", "/etc/sysctl.d"],
    );
}

/// 测试无效的模式表达式（不匹配任何参数）
///
/// 验证使用不匹配任何参数的模式时的行为与系统 sysctl 一致。
#[test]
fn test_pattern_no_match() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_no_match", &["nonexistent.pattern.*"]);
}

/// 测试无效的模式表达式（复杂模式不匹配）
///
/// 验证使用复杂但不匹配任何参数的模式时的行为与系统 sysctl 一致。
#[test]
fn test_complex_pattern_no_match() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_complex_pattern_no_match",
        &["nonexistent.*.invalid.*"],
    );
}

/// 测试无效的选项组合错误
///
/// 验证使用无效的选项组合时的错误处理与系统 sysctl 一致。
/// 注意：系统 sysctl 在使用 -a -w 组合时会忽略 -w，只执行 -a。
#[test]
fn test_invalid_option_combination() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_all_ignore_dynamic(
        "test_invalid_option_combination",
        &["-a", "-w", "kernel.hostname=test"],
    );
}

/// 测试未知选项错误
///
/// 验证使用未知选项时的错误处理与系统 sysctl 一致。
#[test]
fn test_unknown_option() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_unknown_option", &["--unknown-option"]);
}

/// 测试未知短选项错误
///
/// 验证使用未知短选项时的错误处理与系统 sysctl 一致。
#[test]
fn test_unknown_short_option() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_unknown_short_option", &["-Z"]);
}

/// 测试缺少参数的选项错误
///
/// 验证选项缺少必需参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_option_missing_argument() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_option_missing_argument", &["-p"]);
}

/// 测试写入选项缺少参数错误
///
/// 验证 -w 选项缺少参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_option_missing_argument() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_write_option_missing_argument", &["-w"]);
}

/// 测试多个错误的累积效果
///
/// 验证多个错误同时发生时的错误处理与系统 sysctl 一致。
#[test]
fn test_multiple_errors_combined() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_multiple_errors_combined",
        &[
            "nonexistent.param1",
            "kernel..invalid",
            "another.nonexistent",
            ".invalid.leading",
        ],
    );
}

/// 测试写入多个参数时的部分错误
///
/// 验证写入多个参数时部分失败的错误处理与系统 sysctl 一致。
#[test]
fn test_write_partial_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_partial_errors",
        &[
            "--dry-run",
            "-w",
            "kernel.hostname=test",
            "nonexistent.param=value",
            "kernel.domainname=test",
        ],
    );
}

/// 测试模式匹配与不存在参数的组合错误
///
/// 验证模式匹配与不存在参数组合时的错误处理与系统 sysctl 一致。
#[test]
fn test_pattern_with_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_with_nonexistent",
        &["kernel.os*", "nonexistent.param"],
    );
}

/// 测试加载配置文件时的权限错误
///
/// 验证加载无权限访问的配置文件时的错误处理与系统 sysctl 一致。
/// 注意：此测试可能因系统配置而异。
#[test]
fn test_load_permission_denied() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_permission_denied",
        &["--dry-run", "-p", "/root/.ssh/id_rsa"],
    );
}
