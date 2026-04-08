//! sysctl 已弃用选项兼容性测试
//!
//! 测试 sysctl 的已弃用选项与系统 sysctl 的兼容性。
//! 包括 --deprecated 选项和兼容性选项（-o, -x, -d）的测试。

use compat_test::Comparator;

// ==================== --deprecated 选项测试 ====================

/// 测试 --deprecated 选项单独使用
///
/// 验证使用 --deprecated 选项时的行为。
/// 注意：--deprecated 选项通常需要与 -a 组合使用才有意义。
#[test]
fn test_deprecated_option_alone() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_deprecated_option_alone", &["--deprecated"]);
}

/// 测试 --deprecated 与 -a 组合
///
/// 验证使用 --deprecated 和 -a 选项组合时，显示所有参数（包括已弃用的参数）。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_deprecated_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_all", &["-a", "--deprecated"]);
}

/// 测试 --deprecated 与 -A 组合
///
/// 验证使用 --deprecated 和 -A 选项组合时的行为。
#[test]
fn test_deprecated_with_all_alias_a() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_all_alias_a", &["-A", "--deprecated"]);
}

/// 测试 --deprecated 与 -X 组合
///
/// 验证使用 --deprecated 和 -X 选项组合时的行为。
#[test]
fn test_deprecated_with_all_alias_x() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_all_alias_x", &["-X", "--deprecated"]);
}

/// 测试 --deprecated 与 -n 组合
///
/// 验证使用 --deprecated 和 -n 选项组合时，仅显示参数值（包括已弃用参数的值）。
#[test]
fn test_deprecated_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_values", &["-a", "--deprecated", "-n"]);
}

/// 测试 --deprecated 与 -N 组合
///
/// 验证使用 --deprecated 和 -N 选项组合时，仅显示参数名（包括已弃用参数的名称）。
#[test]
fn test_deprecated_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_deprecated_with_names", &["-a", "--deprecated", "-N"]);
}

/// 测试 --deprecated 与 -e 组合
///
/// 验证使用 --deprecated 和 -e 选项组合时的错误处理行为。
#[test]
fn test_deprecated_with_ignore() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_ignore", &["-a", "--deprecated", "-e"]);
}

/// 测试 --deprecated 与 -q 组合
///
/// 验证使用 --deprecated 和 -q 选项组合时的静默模式行为。
#[test]
fn test_deprecated_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_deprecated_with_quiet", &["-a", "--deprecated", "-q"]);
}

/// 测试 --deprecated 与 -r 组合
///
/// 验证使用 --deprecated 和 -r 选项组合时的模式匹配行为。
#[test]
fn test_deprecated_with_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_with_pattern",
        &["--deprecated", "-r", "kernel.*"],
    );
}

/// 测试 --deprecated 与读取特定参数组合
///
/// 验证使用 --deprecated 选项读取特定参数时的行为。
#[test]
fn test_deprecated_with_read_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_with_read_param",
        &["--deprecated", "kernel.ostype"],
    );
}

// ==================== -o 选项测试（兼容性选项，不执行任何操作）====================

/// 测试 -o 选项单独使用
///
/// 验证 -o 选项的行为。-o 是一个兼容性选项，不执行任何操作。
#[test]
fn test_obsolete_o_alone() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_o_alone", &["-o"]);
}

/// 测试 -o 选项与读取参数组合
///
/// 验证 -o 选项与读取参数组合时的行为。
#[test]
fn test_obsolete_o_with_read() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_o_with_read", &["-o", "kernel.ostype"]);
}

/// 测试 -o 选项与 -a 组合
///
/// 验证 -o 选项与 -a 选项组合时的行为。
#[test]
fn test_obsolete_o_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_obsolete_o_with_all", &["-o", "-a"]);
}

/// 测试 -o 选项与 -n 组合
///
/// 验证 -o 选项与 -n 选项组合时的行为。
#[test]
fn test_obsolete_o_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_with_values",
        &["-o", "-n", "kernel.ostype"],
    );
}

/// 测试 -o 选项与 -N 组合
///
/// 验证 -o 选项与 -N 选项组合时的行为。
#[test]
fn test_obsolete_o_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_o_with_names", &["-o", "-N", "kernel.ostype"]);
}

/// 测试 -o 选项与 -w 组合
///
/// 验证 -o 选项与 -w 选项组合时的行为。
#[test]
fn test_obsolete_o_with_write() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_with_write",
        &["-o", "-w", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 -o 选项与 -p 组合
///
/// 验证 -o 选项与 -p 选项组合时的行为。
#[test]
fn test_obsolete_o_with_load() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_o_with_load", &["-o", "-p", "--dry-run"]);
}

// ==================== -x 选项测试（兼容性选项，不执行任何操作）====================

/// 测试 -x 选项单独使用
///
/// 验证 -x 选项的行为。-x 是一个兼容性选项，不执行任何操作。
#[test]
fn test_obsolete_x_alone() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_x_alone", &["-x"]);
}

/// 测试 -x 选项与读取参数组合
///
/// 验证 -x 选项与读取参数组合时的行为。
#[test]
fn test_obsolete_x_with_read() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_x_with_read", &["-x", "kernel.ostype"]);
}

/// 测试 -x 选项与 -a 组合
///
/// 验证 -x 选项与 -a 选项组合时的行为。
#[test]
fn test_obsolete_x_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_obsolete_x_with_all", &["-x", "-a"]);
}

/// 测试 -x 选项与 -n 组合
///
/// 验证 -x 选项与 -n 选项组合时的行为。
#[test]
fn test_obsolete_x_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_x_with_values",
        &["-x", "-n", "kernel.ostype"],
    );
}

/// 测试 -x 选项与 -N 组合
///
/// 验证 -x 选项与 -N 选项组合时的行为。
#[test]
fn test_obsolete_x_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_x_with_names", &["-x", "-N", "kernel.ostype"]);
}

/// 测试 -x 选项与 -w 组合
///
/// 验证 -x 选项与 -w 选项组合时的行为。
#[test]
fn test_obsolete_x_with_write() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_x_with_write",
        &["-x", "-w", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 -x 选项与 -p 组合
///
/// 验证 -x 选项与 -p 选项组合时的行为。
#[test]
fn test_obsolete_x_with_load() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_x_with_load", &["-x", "-p", "--dry-run"]);
}

// ==================== -d 选项测试（帮助别名）====================

/// 测试 -d 选项单独使用
///
/// 验证 -d 选项作为帮助别名的行为。
#[test]
fn test_help_alias_d_alone() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_help_alias_d_alone", &["-d"]);
}

/// 测试 -d 选项与其他选项组合
///
/// 验证 -d 选项与其他选项组合时的行为（应该显示帮助信息）。
#[test]
fn test_help_alias_d_with_options() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_help_alias_d_with_options", &["-d", "-a"]);
}

/// 测试 -d 选项与参数组合
///
/// 验证 -d 选项与参数组合时的行为（应该显示帮助信息）。
#[test]
fn test_help_alias_d_with_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_help_alias_d_with_param", &["-d", "kernel.ostype"]);
}

// ==================== 多个兼容性选项组合测试 ====================

/// 测试 -o 和 -x 组合
///
/// 验证同时使用 -o 和 -x 选项时的行为。
#[test]
fn test_obsolete_o_and_x() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_obsolete_o_and_x", &["-o", "-x", "kernel.ostype"]);
}

/// 测试 -o、-x 和 -a 组合
///
/// 验证同时使用 -o、-x 和 -a 选项时的行为。
#[test]
fn test_obsolete_o_x_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_obsolete_o_x_with_all", &["-o", "-x", "-a"]);
}

/// 测试 -o、-x 和 -n 组合
///
/// 验证同时使用 -o、-x 和 -n 选项时的行为。
#[test]
fn test_obsolete_o_x_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_values",
        &["-o", "-x", "-n", "kernel.ostype"],
    );
}

/// 测试 -o、-x 和 -N 组合
///
/// 验证同时使用 -o、-x 和 -N 选项时的行为。
#[test]
fn test_obsolete_o_x_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_names",
        &["-o", "-x", "-N", "kernel.ostype"],
    );
}

/// 测试 -o、-x 和 -e 组合
///
/// 验证同时使用 -o、-x 和 -e 选项时的行为。
#[test]
fn test_obsolete_o_x_with_ignore() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_ignore",
        &["-o", "-x", "-e", "kernel.nonexistent"],
    );
}

/// 测试 -o、-x 和 -q 组合
///
/// 验证同时使用 -o、-x 和 -q 选项时的行为。
#[test]
fn test_obsolete_o_x_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_quiet",
        &["-o", "-x", "-q", "kernel.ostype"],
    );
}

/// 测试 -o、-x 和 -w 组合
///
/// 验证同时使用 -o、-x 和 -w 选项时的行为。
#[test]
fn test_obsolete_o_x_with_write() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_write",
        &["-o", "-x", "-w", "--dry-run", "kernel.hostname=test"],
    );
}

/// 测试 --deprecated、-o 和 -x 组合
///
/// 验证同时使用 --deprecated、-o 和 -x 选项时的行为。
#[test]
fn test_deprecated_with_obsolete_options() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code(
        "test_deprecated_with_obsolete_options",
        &["--deprecated", "-o", "-x", "-a"],
    );
}

/// 测试 --deprecated、-o、-x 和 -n 组合
///
/// 验证同时使用 --deprecated、-o、-x 和 -n 选项时的行为。
#[test]
fn test_deprecated_obsolete_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code(
        "test_deprecated_obsolete_with_values",
        &["--deprecated", "-o", "-x", "-a", "-n"],
    );
}

/// 测试 --deprecated、-o、-x 和 -N 组合
///
/// 验证同时使用 --deprecated、-o、-x 和 -N 选项时的行为。
#[test]
fn test_deprecated_obsolete_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_obsolete_with_names",
        &["--deprecated", "-o", "-x", "-a", "-N"],
    );
}

// ==================== 边界情况和错误处理测试 ====================

/// 测试 --deprecated 与不存在的参数
///
/// 验证使用 --deprecated 选项读取不存在的参数时的错误处理。
#[test]
fn test_deprecated_with_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_with_nonexistent_param",
        &["--deprecated", "kernel.nonexistent"],
    );
}

/// 测试 --deprecated 与 -e 读取不存在的参数
///
/// 验证使用 --deprecated 和 -e 选项读取不存在的参数时的错误处理。
#[test]
fn test_deprecated_with_ignore_nonexistent() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_with_ignore_nonexistent",
        &["--deprecated", "-e", "kernel.nonexistent"],
    );
}

/// 测试 -o 与不存在的参数
///
/// 验证使用 -o 选项读取不存在的参数时的错误处理。
#[test]
fn test_obsolete_o_with_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_with_nonexistent_param",
        &["-o", "kernel.nonexistent"],
    );
}

/// 测试 -x 与不存在的参数
///
/// 验证使用 -x 选项读取不存在的参数时的错误处理。
#[test]
fn test_obsolete_x_with_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_x_with_nonexistent_param",
        &["-x", "kernel.nonexistent"],
    );
}

/// 测试 -o、-x 与不存在的参数
///
/// 验证同时使用 -o 和 -x 选项读取不存在的参数时的错误处理。
#[test]
fn test_obsolete_o_x_with_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_obsolete_o_x_with_nonexistent_param",
        &["-o", "-x", "kernel.nonexistent"],
    );
}

/// 测试 --deprecated、-o、-x 与不存在的参数
///
/// 验证同时使用 --deprecated、-o 和 -x 选项读取不存在的参数时的错误处理。
#[test]
fn test_deprecated_obsolete_with_nonexistent_param() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_deprecated_obsolete_with_nonexistent_param",
        &["--deprecated", "-o", "-x", "kernel.nonexistent"],
    );
}
