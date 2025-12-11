//! w -h 选项兼容性测试
//!
//! 测试 w 命令 -h/--no-header 选项与系统原生 w 命令的兼容性。
//!
//! **验证需求: 2.1, 2.2**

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

        // 比较静态字段：USER(0), TTY(1), LOGIN@(2), WHAT(最后一列)
        if !our_cols.is_empty() {
            // USER
            if our_cols[0] != system_cols[0] {
                return false;
            }
            // TTY
            if our_cols.len() > 1 && our_cols[1] != system_cols[1] {
                return false;
            }
            // LOGIN@
            if our_cols.len() > 2 && our_cols[2] != system_cols[2] {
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

// 测试 -h 选项与系统命令格式一致
// **验证需求: 2.1**
compat_test!(test_no_header_short_option, {
    let args: &[&str] = &["-h"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison("test_no_header_short_option", args, &our_result, &system_result);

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

// 测试 --no-header 长选项与系统命令格式一致
// **验证需求: 2.1**
compat_test!(test_no_header_long_option, {
    let args: &[&str] = &["--no-header"];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison("test_no_header_long_option", args, &our_result, &system_result);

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
