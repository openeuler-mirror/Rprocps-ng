//! sysctl 显示所有参数兼容性测试
//!
//! 测试显示所有内核参数功能与系统原生 sysctl 命令的兼容性。
//!
//! 测试内容包括：
//! - -a 选项显示所有参数
//! - -A 选项显示所有参数
//! - -a -n 组合（显示所有参数的值）
//! - -a -N 组合（显示所有参数的名称）
//!
//! _需求: 18.2_

#[macro_use]
mod common;

use common::{run_sysctl_command, run_system_sysctl_command};

// 以下导入将在后续任务中使用
#[allow(unused_imports)]
use common::assert_exit_code_compatible_with_log;

// 占位测试 - 验证模块结构正确
// 后续任务将添加具体的兼容性测试
basic_test!(test_compat_display_all_module_structure, {
    // 验证 common 模块可以正常使用
    let result = run_sysctl_command(&["--help"]);
    assert!(result.exit_code == 0 || result.exit_code == 1);
});

// ============================================================================
// 任务 10.2: 测试 -a 选项
// _需求: 18.2_
// ============================================================================

// 测试 -a 选项退出码与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_a_option_exit_code, {
    let args = &["-a"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_display_all_a_option_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -a 选项输出的参数名列表与系统命令一致
// 注意：由于某些参数值是动态变化的（如 kernel.random.uuid），
// 我们只比较参数名列表，而不是完整的输出
// _需求: 18.2_
compat_test!(test_display_all_a_option_param_names, {
    let args = &["-a"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 提取参数名列表
    let our_names: Vec<&str> = our_result
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    let system_names: Vec<&str> = system_result
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    // 比较参数名列表
    assert_eq!(
        our_names, system_names,
        "参数名列表不一致\n重构版本行数: {}\n原生版本行数: {}",
        our_names.len(),
        system_names.len()
    );
});

// 测试 -a 选项输出格式正确（每行都是 name = value 格式）
// _需求: 18.2_
basic_test!(test_display_all_a_option_format, {
    let result = run_sysctl_command(&["-a"]);

    // 验证命令成功执行
    assert!(result.is_success(), "sysctl -a 应该成功执行");

    // 验证输出不为空
    assert!(!result.stdout.is_empty(), "sysctl -a 输出不应为空");

    // 验证每行都符合 "name = value" 格式
    for line in result.stdout.lines() {
        // 跳过空行
        if line.is_empty() {
            continue;
        }

        // 每行应该包含 " = " 分隔符
        assert!(
            line.contains(" = "),
            "输出行应该包含 ' = ' 分隔符: {:?}",
            line
        );

        // 参数名不应为空
        let parts: Vec<&str> = line.splitn(2, " = ").collect();
        assert!(!parts[0].is_empty(), "参数名不应为空: {:?}", line);
    }
});

// ============================================================================
// 任务 10.3: 测试 -A 选项
// _需求: 18.2_
// ============================================================================

// 占位：测试 -A 选项显示所有参数
// 验证输出与系统命令一致
// _需求: 18.2_
// TODO: 在任务 10.3 中实现

// ============================================================================
// 任务 10.4: 测试 -a -n 组合
// _需求: 18.2_
// ============================================================================

// 占位：测试 -a -n 组合（显示所有参数的值）
// 验证输出与系统命令一致
// _需求: 18.2_
// TODO: 在任务 10.4 中实现

// ============================================================================
// 任务 10.5: 测试 -a -N 组合
// _需求: 18.2_
// ============================================================================

// 占位：测试 -a -N 组合（显示所有参数的名称）
// 验证输出与系统命令一致
// _需求: 18.2_
// TODO: 在任务 10.5 中实现
