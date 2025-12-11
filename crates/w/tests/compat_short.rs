//! w -s 选项兼容性测试
//!
//! 测试 w 命令 -s/--short 选项与系统原生 w 命令的兼容性。
//!
//! **验证需求: 3.1, 3.2**

#[macro_use]
mod common;

use common::{prelude::*, CompareMode, Comparator, extract_column_headers, run_system_w_command, run_w_command};

// ============================================================================
// -s/--short 选项兼容性测试
//
// 验证短格式输出与系统 w 命令一致
// **验证需求: 3.1, 3.2**
// ============================================================================

// 测试 -s 选项退出码与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_exit_code_compatibility, {
    let args: &[&str] = &["-s"];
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
        compare_result.error_message("test_short_exit_code_compatibility", args)
    );
});

// 测试 -s 选项标准错误与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_stderr_compatibility, {
    let args: &[&str] = &["-s"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StderrExact],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_short_stderr_compatibility", args)
    );
});

// 测试 -s 选项输出格式与系统命令一致
// **验证需求: 3.1, 3.2**
compat_test!(test_short_output_format_compatibility, {
    let args: &[&str] = &["-s"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,  // 自动过滤动态值
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_short_output_format_compatibility", args)
    );
});

// 测试 --short 长选项退出码与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_long_option_exit_code_compatibility, {
    let args: &[&str] = &["--short"];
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
        compare_result.error_message("test_short_long_option_exit_code_compatibility", args)
    );
});

// 测试 --short 长选项标准错误与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_long_option_stderr_compatibility, {
    let args: &[&str] = &["--short"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StderrExact],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_short_long_option_stderr_compatibility", args)
    );
});

// 测试 --short 长选项输出格式与系统命令一致
// **验证需求: 3.1, 3.2**
compat_test!(test_short_long_option_output_format_compatibility, {
    let args: &[&str] = &["--short"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_short_long_option_output_format_compatibility", args)
    );
});

// 测试 -s 选项列标题与系统命令一致（应省略 LOGIN@、JCPU、PCPU）
// **验证需求: 3.2**
compat_test!(test_short_column_headers_compatibility, {
    let args: &[&str] = &["-s"];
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
        compare_result.error_message("test_short_column_headers_compatibility", args)
    );

    // 额外验证列标题
    let our_headers = extract_column_headers(&our_result.stdout);
    let system_headers = extract_column_headers(&system_result.stdout);

    assert!(our_headers.is_some(), "应能从重构版本提取列标题");
    assert!(system_headers.is_some(), "应能从系统版本提取列标题");

    let our_headers = our_headers.unwrap();
    let system_headers = system_headers.unwrap();

    assert_eq!(
        our_headers, system_headers,
        "列标题应与系统 w 命令一致\n重构: {:?}\n系统: {:?}",
        our_headers, system_headers
    );

    // 验证短格式应省略 LOGIN@、JCPU、PCPU 列
    assert!(
        !our_headers.contains(&"LOGIN@".to_string()),
        "短格式不应包含 LOGIN@ 列"
    );
    assert!(
        !our_headers.contains(&"JCPU".to_string()),
        "短格式不应包含 JCPU 列"
    );
    assert!(
        !our_headers.contains(&"PCPU".to_string()),
        "短格式不应包含 PCPU 列"
    );
});

// 测试 -s 与 -h 组合选项与系统命令一致
// **验证需求: 3.1, 2.1**
compat_test!(test_short_no_header_combination_compatibility, {
    let args: &[&str] = &["-s", "-h"];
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
        compare_result.error_message("test_short_no_header_combination_compatibility", args)
    );
});
