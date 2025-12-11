//! w -h 选项兼容性测试
//!
//! 测试 w 命令 -h/--no-header 选项与系统原生 w 命令的兼容性。
//!
//! **验证需求: 2.1, 2.2**

#[macro_use]
mod common;

use common::{prelude::*, CompareMode, Comparator, run_system_w_command, run_w_command};

// ============================================================================
// -h/--no-header 选项兼容性测试
//
// 验证不显示标题行的输出与系统 w 命令一致
// **验证需求: 2.1, 2.2**
// ============================================================================

// 测试 -h 选项与系统命令格式一致
// **验证需求: 2.1**
compat_test!(test_no_header_short_option, {
    let args: &[&str] = &["-h"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_no_header_short_option", args)
    );
});

// 测试 --no-header 长选项与系统命令格式一致
// **验证需求: 2.1**
compat_test!(test_no_header_long_option, {
    let args: &[&str] = &["--no-header"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_no_header_long_option", args)
    );
});
