//! w 默认输出兼容性测试
//!
//! 测试 w 命令默认输出与系统原生 w 命令的兼容性。
//!
//! **验证需求: 1.1, 1.2, 1.3**

#[macro_use]
mod common;

use common::{
    prelude::*, CompareMode, Comparator, count_sessions, extract_column_headers,
    run_system_w_command, run_w_command,
};

// ============================================================================
// 默认输出兼容性测试
//
// 验证 w 命令默认输出与系统 w 命令一致
// **验证需求: 1.1, 1.2, 1.3**
// ============================================================================

// 测试默认输出退出码与系统命令一致
// **验证需求: 1.1**
compat_test!(test_default_exit_code_compatibility, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_exit_code_compatibility", args)
    );
});

// 测试默认输出格式与系统命令一致
// **验证需求: 1.3**
compat_test!(test_default_output_format_compatibility, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,  // 自动过滤动态值（时间、负载等）
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_output_format_compatibility", args)
    );
});

// 测试默认输出列标题与系统命令一致
// **验证需求: 1.2, 1.3**
compat_test!(test_default_column_headers_compatibility, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 使用新框架进行整体对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_column_headers_compatibility", args)
    );

    // 额外验证列标题
    let our_headers = extract_column_headers(&our_result.stdout);
    let system_headers = extract_column_headers(&system_result.stdout);

    assert!(our_headers.is_some(), "应能从重构版本提取列标题");
    assert!(system_headers.is_some(), "应能从系统版本提取列标题");

    assert_eq!(
        our_headers.unwrap(),
        system_headers.unwrap(),
        "列标题应与系统 w 命令一致"
    );
});

// 测试默认输出会话数与系统命令一致
// **验证需求: 1.1, 1.2**
compat_test!(test_default_session_count_compatibility, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 使用新框架进行整体对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_session_count_compatibility", args)
    );

    // 额外验证会话数
    let our_count = count_sessions(&our_result.stdout, true);
    let system_count = count_sessions(&system_result.stdout, true);

    assert_eq!(
        our_count, system_count,
        "会话数应与系统 w 命令一致\n重构版本: {}\n系统版本: {}",
        our_count, system_count
    );
});
