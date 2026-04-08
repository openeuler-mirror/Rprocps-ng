//! sysctl 组合选项兼容性测试
//!
//! 测试 sysctl 多个选项组合使用时与系统 sysctl 的兼容性。
//! 包括显示选项、输出格式选项、错误处理选项、写入选项等的各种组合。

use compat_test::Comparator;

// ==================== -a 与输出格式选项组合 ====================

/// 测试 -a -n 组合（显示所有参数值）
///
/// 验证使用 -a 和 -n 选项组合时，显示所有参数的值（不包含参数名）。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_all_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_all_with_values", &["-a", "-n"]);
}

/// 测试 -a -N 组合（显示所有参数名）
///
/// 验证使用 -a 和 -N 选项组合时，显示所有参数的名称（不包含参数值）。
#[test]
fn test_all_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_all_with_names", &["-a", "-N"]);
}

/// 测试 -a -e 组合（显示所有参数并忽略错误）
///
/// 验证使用 -a 和 -e 选项组合时，显示所有参数并忽略读取错误。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_all_with_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_all_with_ignore_errors", &["-a", "-e"]);
}

// ==================== -w 与其他选项组合 ====================

/// 测试 -w -q 组合（静默写入）
///
/// 验证使用 -w 和 -q 选项组合时，静默执行写入操作（不输出信息）。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_with_quiet",
        &["-w", "-q", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 -w --dry-run 组合（模拟写入）
///
/// 验证使用 -w 和 --dry-run 选项组合时，模拟写入操作但不实际修改参数。
#[test]
fn test_write_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_with_dry_run",
        &["-w", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 -w -q --dry-run 三选项组合（静默模拟写入）
///
/// 验证使用 -w、-q 和 --dry-run 选项组合时，静默模拟写入操作。
#[test]
fn test_write_quiet_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_quiet_dry_run",
        &["-w", "-q", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 -w --dry-run 多个参数
///
/// 验证使用 -w 和 --dry-run 选项组合写入多个参数时的行为。
#[test]
fn test_write_dry_run_multiple() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_dry_run_multiple",
        &[
            "-w",
            "--dry-run",
            "kernel.hostname=test1",
            "kernel.domainname=test2",
        ],
    );
}

// ==================== -p 与其他选项组合 ====================

/// 测试 -p -q 组合（静默加载）
///
/// 验证使用 -p 和 -q 选项组合时，静默加载配置文件（不输出信息）。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_load_with_quiet", &["-p", "-q", "--dry-run"]);
}

/// 测试 -p --dry-run 组合（模拟加载）
///
/// 验证使用 -p 和 --dry-run 选项组合时，模拟加载配置文件但不实际修改参数。
#[test]
fn test_load_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_load_with_dry_run", &["-p", "--dry-run"]);
}

/// 测试 -p -q --dry-run 三选项组合（静默模拟加载）
///
/// 验证使用 -p、-q 和 --dry-run 选项组合时，静默模拟加载配置文件。
#[test]
fn test_load_quiet_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_load_quiet_dry_run", &["-p", "-q", "--dry-run"]);
}

// ==================== -r 与输出格式选项组合 ====================

/// 测试 -r -n 组合（模式匹配 + 值输出）
///
/// 验证使用 -r 和 -n 选项组合时，显示匹配模式的参数值（不包含参数名）。
#[test]
fn test_pattern_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_values", &["-r", "^kernel\\.os", "-n"]);
}

/// 测试 -r -N 组合（模式匹配 + 名称输出）
///
/// 验证使用 -r 和 -N 选项组合时，显示匹配模式的参数名（不包含参数值）。
#[test]
fn test_pattern_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_names", &["-r", "^kernel\\.os", "-N"]);
}

/// 测试 -r -e 组合（模式匹配 + 忽略错误）
///
/// 验证使用 -r 和 -e 选项组合时，显示匹配模式的参数并忽略读取错误。
#[test]
fn test_pattern_with_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_with_ignore_errors",
        &["-r", "^kernel\\.os", "-e"],
    );
}

/// 测试 -r -n 组合（复杂模式）
///
/// 验证使用 -r 和 -n 选项组合时，使用复杂正则表达式模式匹配参数。
#[test]
fn test_pattern_values_complex() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_values_complex",
        &["-r", "^net\\.ipv4\\.tcp_", "-n"],
    );
}

/// 测试 -r -N 组合（通配符模式）
///
/// 验证使用 -r 和 -N 选项组合时，使用通配符模式匹配参数名。
#[test]
fn test_pattern_names_wildcard() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_names_wildcard", &["-r", "kernel.*", "-N"]);
}

// ==================== -a 与多个选项组合 ====================

/// 测试 -a -n -r 三选项组合
///
/// 验证使用 -a、-n 和 -r 选项组合时的行为。
/// 注意：-a 和 -r 可能存在冲突，测试实际行为。
#[test]
fn test_all_values_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code(
        "test_all_values_pattern",
        &["-a", "-n", "-r", "^kernel\\.os"],
    );
}

/// 测试 -a -N -e 三选项组合
///
/// 验证使用 -a、-N 和 -e 选项组合时，显示所有参数名并忽略错误。
#[test]
fn test_all_names_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_all_names_ignore_errors", &["-a", "-N", "-e"]);
}

/// 测试 -a -n -e 三选项组合
///
/// 验证使用 -a、-n 和 -e 选项组合时，显示所有参数值并忽略错误。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_all_values_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_all_values_ignore_errors", &["-a", "-n", "-e"]);
}

// ==================== 读取参数与选项组合 ====================

/// 测试读取参数 + -n -e 组合
///
/// 验证读取特定参数时使用 -n 和 -e 选项组合的行为。
#[test]
fn test_read_values_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_read_values_ignore_errors",
        &[
            "-n",
            "-e",
            "kernel.ostype",
            "kernel.nonexistent",
            "kernel.osrelease",
        ],
    );
}

/// 测试读取参数 + -N -e 组合
///
/// 验证读取特定参数时使用 -N 和 -e 选项组合的行为。
#[test]
fn test_read_names_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_read_names_ignore_errors",
        &[
            "-N",
            "-e",
            "kernel.ostype",
            "kernel.nonexistent",
            "kernel.osrelease",
        ],
    );
}

/// 测试读取参数 + -n -q 组合
///
/// 验证读取特定参数时使用 -n 和 -q 选项组合的行为（静默模式下仅显示值）。
#[test]
fn test_read_values_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_read_values_quiet",
        &["-n", "-q", "kernel.ostype", "kernel.osrelease"],
    );
}

/// 测试读取参数 + -N -q 组合
///
/// 验证读取特定参数时使用 -N 和 -q 选项组合的行为（静默模式下仅显示名称）。
#[test]
fn test_read_names_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_read_names_quiet",
        &["-N", "-q", "kernel.ostype", "kernel.osrelease"],
    );
}

// ==================== 写入操作与错误处理组合 ====================

/// 测试 -w -e 组合（写入并忽略错误）
///
/// 验证使用 -w 和 -e 选项组合时，写入参数并忽略错误。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_ignore_errors",
        &[
            "-w",
            "-e",
            "--dry-run",
            "kernel.hostname=test",
            "kernel.nonexistent=value",
        ],
    );
}

/// 测试 -w -e -q 三选项组合
///
/// 验证使用 -w、-e 和 -q 选项组合时，静默写入并忽略错误。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_write_ignore_errors_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_ignore_errors_quiet",
        &[
            "-w",
            "-e",
            "-q",
            "--dry-run",
            "kernel.hostname=test",
            "kernel.nonexistent=value",
        ],
    );
}

// ==================== 模式匹配与错误处理组合 ====================

/// 测试 -r -e -n 三选项组合
///
/// 验证使用 -r、-e 和 -n 选项组合时，模式匹配、忽略错误并仅显示值。
#[test]
fn test_pattern_ignore_errors_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_ignore_errors_values",
        &["-r", "^kernel\\.os", "-e", "-n"],
    );
}

/// 测试 -r -e -N 三选项组合
///
/// 验证使用 -r、-e 和 -N 选项组合时，模式匹配、忽略错误并仅显示名称。
#[test]
fn test_pattern_ignore_errors_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_ignore_errors_names",
        &["-r", "^kernel\\.os", "-e", "-N"],
    );
}

/// 测试 -r -q 组合
///
/// 验证使用 -r 和 -q 选项组合时，静默模式下的模式匹配。
#[test]
fn test_pattern_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_quiet", &["-r", "^kernel\\.os", "-q"]);
}

// ==================== 复杂组合测试 ====================

/// 测试 -a -n -e -q 四选项组合
///
/// 验证使用 -a、-n、-e 和 -q 选项组合时的行为。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_all_values_ignore_errors_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code(
        "test_all_values_ignore_errors_quiet",
        &["-a", "-n", "-e", "-q"],
    );
}

/// 测试 -r -n -e -q 四选项组合
///
/// 验证使用 -r、-n、-e 和 -q 选项组合时的行为。
#[test]
fn test_pattern_values_ignore_errors_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_values_ignore_errors_quiet",
        &["-r", "^kernel\\.os", "-n", "-e", "-q"],
    );
}

/// 测试 -w --dry-run -e 三选项组合
///
/// 验证使用 -w、--dry-run 和 -e 选项组合时，模拟写入并忽略错误。
#[test]
fn test_write_dry_run_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_dry_run_ignore_errors",
        &[
            "-w",
            "--dry-run",
            "-e",
            "kernel.hostname=test",
            "kernel.nonexistent=value",
        ],
    );
}

/// 测试 -p --dry-run -e 三选项组合
///
/// 验证使用 -p、--dry-run 和 -e 选项组合时，模拟加载并忽略错误。
#[test]
fn test_load_dry_run_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code(
        "test_load_dry_run_ignore_errors",
        &["-p", "--dry-run", "-e"],
    );
}

// ==================== 边界情况和特殊组合 ====================

/// 测试 -n -N 冲突组合
///
/// 验证同时使用 -n 和 -N 选项时的行为（这两个选项互斥）。
#[test]
fn test_values_names_conflict() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_values_names_conflict", &["-n", "-N", "kernel.ostype"]);
}

/// 测试 -a 与具体参数组合
///
/// 验证同时使用 -a 选项和具体参数时的行为。
#[test]
fn test_all_with_specific_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_all_with_specific_param", &["-a", "kernel.ostype"]);
}

/// 测试 -r 与具体参数组合
///
/// 验证同时使用 -r 选项和具体参数时的行为。
#[test]
fn test_pattern_with_specific_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_with_specific_param",
        &["-r", "^kernel\\.os", "kernel.ostype"],
    );
}

/// 测试 --dry-run 与读取操作组合
///
/// 验证使用 --dry-run 选项进行读取操作时的行为（应正常执行）。
#[test]
fn test_dry_run_with_read() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_dry_run_with_read",
        &["--dry-run", "kernel.ostype", "kernel.osrelease"],
    );
}

/// 测试 -b -n 组合
///
/// 验证同时使用 -b 和 -n 选项时的行为。
#[test]
fn test_binary_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_with_values", &["-b", "-n", "kernel.ostype"]);
}

/// 测试 -b -N 组合
///
/// 验证同时使用 -b 和 -N 选项时的行为。
#[test]
fn test_binary_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_binary_with_names", &["-b", "-N", "kernel.ostype"]);
}
