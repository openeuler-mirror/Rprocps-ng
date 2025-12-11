//! w -s 选项兼容性测试
//!
//! 测试 w 命令 -s/--short 选项与系统原生 w 命令的兼容性。
//!
//! **验证需求: 3.1, 3.2**

#[macro_use]
mod common;

use common::{log_test_comparison, run_system_w_command, run_w_command};

/// 比较两个输出的格式是否一致（忽略动态数据如 IDLE 时间）
fn compare_output_format(our: &str, system: &str) -> bool {
    let our_lines: Vec<&str> = our.lines().collect();
    let system_lines: Vec<&str> = system.lines().collect();

    // 行数必须相同
    if our_lines.len() != system_lines.len() {
        return false;
    }

    // 比较每一行的列数和用户名、TTY 等静态字段
    for (our_line, system_line) in our_lines.iter().zip(system_lines.iter()) {
        let our_cols: Vec<&str> = our_line.split_whitespace().collect();
        let system_cols: Vec<&str> = system_line.split_whitespace().collect();

        // 列数必须相同
        if our_cols.len() != system_cols.len() {
            return false;
        }

        // 比较静态字段：USER(0), TTY(1), WHAT(最后一列)
        if !our_cols.is_empty() {
            // USER
            if our_cols[0] != system_cols[0] {
                return false;
            }
            // TTY
            if our_cols.len() > 1 && our_cols[1] != system_cols[1] {
                return false;
            }
            // WHAT (最后一列)
            if our_cols.last() != system_cols.last() {
                return false;
            }
        }
    }

    true
}

/// 提取列标题
fn extract_column_headers(output: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() < 2 {
        return None;
    }

    // 列标题通常在第二行（第一行是系统信息标题）
    let header_line = lines[1];
    let headers: Vec<String> = header_line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if headers.is_empty() {
        None
    } else {
        Some(headers)
    }
}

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

    log_test_comparison(
        "test_short_exit_code_compatibility",
        args,
        &our_result,
        &system_result,
    );

    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "退出码不一致\n重构: {}\n系统: {}",
        our_result.exit_code, system_result.exit_code
    );
});

// 测试 -s 选项标准错误与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_stderr_compatibility, {
    let args: &[&str] = &["-s"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_stderr_compatibility",
        args,
        &our_result,
        &system_result,
    );

    assert_eq!(
        our_result.stderr, system_result.stderr,
        "标准错误不一致\n重构:\n{}\n系统:\n{}",
        our_result.stderr, system_result.stderr
    );
});

// 测试 -s 选项输出格式与系统命令一致
// **验证需求: 3.1, 3.2**
compat_test!(test_short_output_format_compatibility, {
    let args: &[&str] = &["-s"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_output_format_compatibility",
        args,
        &our_result,
        &system_result,
    );

    // 输出格式必须一致（忽略动态数据）
    assert!(
        compare_output_format(&our_result.stdout, &system_result.stdout),
        "输出格式不一致\n重构:\n{}\n系统:\n{}",
        our_result.stdout, system_result.stdout
    );
});

// 测试 --short 长选项退出码与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_long_option_exit_code_compatibility, {
    let args: &[&str] = &["--short"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_long_option_exit_code_compatibility",
        args,
        &our_result,
        &system_result,
    );

    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "退出码不一致\n重构: {}\n系统: {}",
        our_result.exit_code, system_result.exit_code
    );
});

// 测试 --short 长选项标准错误与系统命令一致
// **验证需求: 3.1**
compat_test!(test_short_long_option_stderr_compatibility, {
    let args: &[&str] = &["--short"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_long_option_stderr_compatibility",
        args,
        &our_result,
        &system_result,
    );

    assert_eq!(
        our_result.stderr, system_result.stderr,
        "标准错误不一致\n重构:\n{}\n系统:\n{}",
        our_result.stderr, system_result.stderr
    );
});

// 测试 --short 长选项输出格式与系统命令一致
// **验证需求: 3.1, 3.2**
compat_test!(test_short_long_option_output_format_compatibility, {
    let args: &[&str] = &["--short"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_long_option_output_format_compatibility",
        args,
        &our_result,
        &system_result,
    );

    // 输出格式必须一致（忽略动态数据）
    assert!(
        compare_output_format(&our_result.stdout, &system_result.stdout),
        "输出格式不一致\n重构:\n{}\n系统:\n{}",
        our_result.stdout, system_result.stdout
    );
});

// 测试 -s 选项列标题与系统命令一致（应省略 LOGIN@、JCPU、PCPU）
// **验证需求: 3.2**
compat_test!(test_short_column_headers_compatibility, {
    let args: &[&str] = &["-s"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_short_column_headers_compatibility",
        args,
        &our_result,
        &system_result,
    );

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

    log_test_comparison(
        "test_short_no_header_combination_compatibility",
        args,
        &our_result,
        &system_result,
    );

    // 退出码必须一致
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "退出码不一致\n重构: {}\n系统: {}",
        our_result.exit_code, system_result.exit_code
    );

    // 标准错误必须一致
    assert_eq!(
        our_result.stderr, system_result.stderr,
        "标准错误不一致\n重构:\n{}\n系统:\n{}",
        our_result.stderr, system_result.stderr
    );

    // 输出格式必须一致（忽略动态数据）
    assert!(
        compare_output_format(&our_result.stdout, &system_result.stdout),
        "输出格式不一致\n重构:\n{}\n系统:\n{}",
        our_result.stdout, system_result.stdout
    );
});
