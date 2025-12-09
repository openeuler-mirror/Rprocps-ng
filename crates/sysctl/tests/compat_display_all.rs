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

// 测试 -a 选项完整输出与系统命令一致
// 注意：某些参数值是动态变化的（如 kernel.random.uuid, kernel.random.boot_id），
// 这些参数需要特殊处理
// _需求: 18.2_
compat_test!(test_display_all_a_option_full_output, {
    let args = &["-a"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 定义动态变化的参数（这些参数的值会在两次调用之间变化）
    let dynamic_params = [
        "kernel.random.uuid",
        "kernel.random.boot_id",
        "kernel.random.entropy_avail",
        "kernel.ns_last_pid",
        "kernel.sched_domain",
        // 文件系统统计信息会动态变化
        "fs.dentry-state",
        "fs.inode-nr",
        "fs.inode-state",
        "fs.file-nr",
        // 内存相关统计会动态变化
        "vm.stat_refresh",
    ];

    // 直接逐行比较输出（因为多行值参数会产生多行输出）
    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    // 比较行数
    if our_lines.len() != system_lines.len() {
        eprintln!("输出行数不一致:");
        eprintln!("  重构版本: {} 行", our_lines.len());
        eprintln!("  原生版本: {} 行", system_lines.len());
    }

    // 逐行比较
    let mut differences = Vec::new();
    let max_lines = our_lines.len().max(system_lines.len());

    for i in 0..max_lines {
        let our_line = our_lines.get(i).unwrap_or(&"<缺失>");
        let system_line = system_lines.get(i).unwrap_or(&"<缺失>");

        if our_line != system_line {
            // 检查是否是动态参数
            let is_dynamic = dynamic_params.iter().any(|p| {
                our_line.starts_with(p) || system_line.starts_with(p)
            });

            if !is_dynamic {
                differences.push((i + 1, *our_line, *system_line));
            }
        }
    }

    // 如果有差异，输出详细信息
    if !differences.is_empty() {
        eprintln!("发现 {} 行不一致:", differences.len());
        for (line_num, our_line, system_line) in &differences {
            eprintln!("  第 {} 行:", line_num);
            eprintln!("    重构版本: {:?}", our_line);
            eprintln!("    原生版本: {:?}", system_line);
        }
    }

    // 断言没有差异
    assert!(
        differences.is_empty(),
        "发现 {} 行输出与系统命令不一致",
        differences.len()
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

// 测试 -A 选项退出码与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_upper_a_option_exit_code, {
    let args = &["-A"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_display_all_upper_a_option_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -A 选项输出与 -a 选项一致
// 根据需求 18.2，-A 选项应与 -a 行为一致
// _需求: 18.2_
basic_test!(test_display_all_upper_a_option_same_as_lower_a, {
    let result_lower_a = run_sysctl_command(&["-a"]);
    let result_upper_a = run_sysctl_command(&["-A"]);

    // 退出码应该一致
    assert_eq!(
        result_lower_a.exit_code, result_upper_a.exit_code,
        "-A 和 -a 的退出码应该一致"
    );

    // 提取参数名列表进行比较（因为某些值可能在两次调用之间变化）
    let names_lower_a: Vec<&str> = result_lower_a
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    let names_upper_a: Vec<&str> = result_upper_a
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    assert_eq!(
        names_lower_a, names_upper_a,
        "-A 和 -a 输出的参数名列表应该一致"
    );
});

// 测试 -A 选项完整输出与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_upper_a_option_full_output, {
    let args = &["-A"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 定义动态变化的参数（这些参数的值会在两次调用之间变化）
    let dynamic_params = [
        "kernel.random.uuid",
        "kernel.random.boot_id",
        "kernel.random.entropy_avail",
        "kernel.ns_last_pid",
        "kernel.sched_domain",
        // 文件系统统计信息会动态变化
        "fs.dentry-state",
        "fs.inode-nr",
        "fs.inode-state",
        "fs.file-nr",
        // 内存相关统计会动态变化
        "vm.stat_refresh",
    ];

    // 直接逐行比较输出
    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    // 比较行数
    if our_lines.len() != system_lines.len() {
        eprintln!("输出行数不一致:");
        eprintln!("  重构版本: {} 行", our_lines.len());
        eprintln!("  原生版本: {} 行", system_lines.len());
    }

    // 逐行比较
    let mut differences = Vec::new();
    let max_lines = our_lines.len().max(system_lines.len());

    for i in 0..max_lines {
        let our_line = our_lines.get(i).unwrap_or(&"<缺失>");
        let system_line = system_lines.get(i).unwrap_or(&"<缺失>");

        if our_line != system_line {
            // 检查是否是动态参数
            let is_dynamic = dynamic_params.iter().any(|p| {
                our_line.starts_with(p) || system_line.starts_with(p)
            });

            if !is_dynamic {
                differences.push((i + 1, *our_line, *system_line));
            }
        }
    }

    // 如果有差异，输出详细信息
    if !differences.is_empty() {
        eprintln!("发现 {} 行不一致:", differences.len());
        for (line_num, our_line, system_line) in &differences {
            eprintln!("  第 {} 行:", line_num);
            eprintln!("    重构版本: {:?}", our_line);
            eprintln!("    原生版本: {:?}", system_line);
        }
    }

    // 断言没有差异
    assert!(
        differences.is_empty(),
        "发现 {} 行输出与系统命令不一致",
        differences.len()
    );
});

// ============================================================================
// 任务 10.4: 测试 -a -n 组合
// _需求: 18.2_
// ============================================================================

// 测试 -a -n 组合退出码与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_a_n_option_exit_code, {
    let args = &["-a", "-n"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_display_all_a_n_option_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -a -n 组合输出行数与系统命令一致
// -n 选项仅显示参数值，每行一个值
// _需求: 18.2_
compat_test!(test_display_all_a_n_option_line_count, {
    let args = &["-a", "-n"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    assert_eq!(
        our_lines.len(),
        system_lines.len(),
        "-a -n 输出行数不一致\n重构版本: {} 行\n原生版本: {} 行",
        our_lines.len(),
        system_lines.len()
    );
});

// 测试 -a -n 组合完整输出与系统命令一致
// 注意：某些参数值是动态变化的（如 kernel.random.uuid），需要特殊处理
// _需求: 18.2_
compat_test!(test_display_all_a_n_option_full_output, {
    let args = &["-a", "-n"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 同时获取 -a 的输出以获取参数名列表（用于识别动态参数）
    let _our_result_with_names = run_sysctl_command(&["-a"]);
    let system_result_with_names = run_system_sysctl_command(&["-a"]).expect("系统 sysctl 命令执行失败");

    // 定义动态变化的参数（这些参数的值会在两次调用之间变化）
    let dynamic_params = [
        "kernel.random.uuid",
        "kernel.random.boot_id",
        "kernel.random.entropy_avail",
        "kernel.ns_last_pid",
        "kernel.sched_domain",
        // 文件系统统计信息会动态变化
        "fs.dentry-state",
        "fs.inode-nr",
        "fs.inode-state",
        "fs.file-nr",
        // 内存相关统计会动态变化
        "vm.stat_refresh",
    ];

    // 从 -a 输出中提取参数名列表
    let param_names: Vec<&str> = system_result_with_names
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    // 直接逐行比较输出
    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    // 逐行比较
    let mut differences = Vec::new();
    let max_lines = our_lines.len().max(system_lines.len());

    for i in 0..max_lines {
        let our_line = our_lines.get(i).unwrap_or(&"<缺失>");
        let system_line = system_lines.get(i).unwrap_or(&"<缺失>");

        if our_line != system_line {
            // 检查是否是动态参数（通过索引查找对应的参数名）
            let is_dynamic = if i < param_names.len() {
                dynamic_params.iter().any(|p| param_names[i].starts_with(p))
            } else {
                false
            };

            if !is_dynamic {
                differences.push((i + 1, *our_line, *system_line));
            }
        }
    }

    // 如果有差异，输出详细信息
    if !differences.is_empty() {
        eprintln!("发现 {} 行不一致:", differences.len());
        for (line_num, our_line, system_line) in &differences {
            // 尝试获取对应的参数名
            let param_name = if *line_num <= param_names.len() {
                param_names[*line_num - 1]
            } else {
                "<未知>"
            };
            eprintln!("  第 {} 行 ({}):", line_num, param_name);
            eprintln!("    重构版本: {:?}", our_line);
            eprintln!("    原生版本: {:?}", system_line);
        }
    }

    // 断言没有差异
    assert!(
        differences.is_empty(),
        "发现 {} 行输出与系统命令不一致",
        differences.len()
    );
});

// 测试 -a -n 组合输出格式正确（每行只有值，没有参数名）
// _需求: 18.2_
basic_test!(test_display_all_a_n_option_format, {
    let result = run_sysctl_command(&["-a", "-n"]);

    // 验证命令成功执行
    assert!(result.is_success(), "sysctl -a -n 应该成功执行");

    // 验证输出不为空
    assert!(!result.stdout.is_empty(), "sysctl -a -n 输出不应为空");

    // 验证每行都不包含 " = " 分隔符（因为 -n 只显示值）
    for line in result.stdout.lines() {
        // 跳过空行
        if line.is_empty() {
            continue;
        }

        // 每行不应该包含 " = " 分隔符
        assert!(
            !line.contains(" = "),
            "-n 选项输出不应包含 ' = ' 分隔符: {:?}",
            line
        );
    }
});

// 测试 -a -n 与 -an 组合形式一致
// _需求: 18.2_
basic_test!(test_display_all_an_combined_option, {
    let result_separate = run_sysctl_command(&["-a", "-n"]);
    let result_combined = run_sysctl_command(&["-an"]);

    // 退出码应该一致
    assert_eq!(
        result_separate.exit_code, result_combined.exit_code,
        "-a -n 和 -an 的退出码应该一致"
    );

    // 输出行数应该一致
    let lines_separate: Vec<&str> = result_separate.stdout.lines().collect();
    let lines_combined: Vec<&str> = result_combined.stdout.lines().collect();

    assert_eq!(
        lines_separate.len(),
        lines_combined.len(),
        "-a -n 和 -an 输出行数应该一致"
    );
});

// ============================================================================
// 任务 10.5: 测试 -a -N 组合
// _需求: 18.2_
// ============================================================================

// 测试 -a -N 组合退出码与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_a_upper_n_option_exit_code, {
    let args = &["-a", "-N"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    assert_exit_code_compatible_with_log(
        "test_display_all_a_upper_n_option_exit_code",
        args,
        &our_result,
        &system_result,
    );
});

// 测试 -a -N 组合输出行数与系统命令一致
// -N 选项仅显示参数名，每行一个名称
// _需求: 18.2_
compat_test!(test_display_all_a_upper_n_option_line_count, {
    let args = &["-a", "-N"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    assert_eq!(
        our_lines.len(),
        system_lines.len(),
        "-a -N 输出行数不一致\n重构版本: {} 行\n原生版本: {} 行",
        our_lines.len(),
        system_lines.len()
    );
});

// 测试 -a -N 组合完整输出与系统命令一致
// _需求: 18.2_
compat_test!(test_display_all_a_upper_n_option_full_output, {
    let args = &["-a", "-N"];
    let our_result = run_sysctl_command(args);
    let system_result = run_system_sysctl_command(args).expect("系统 sysctl 命令执行失败");

    // 直接逐行比较输出
    let our_lines: Vec<&str> = our_result.stdout.lines().collect();
    let system_lines: Vec<&str> = system_result.stdout.lines().collect();

    // 逐行比较
    let mut differences = Vec::new();
    let max_lines = our_lines.len().max(system_lines.len());

    for i in 0..max_lines {
        let our_line = our_lines.get(i).unwrap_or(&"<缺失>");
        let system_line = system_lines.get(i).unwrap_or(&"<缺失>");

        if our_line != system_line {
            differences.push((i + 1, *our_line, *system_line));
        }
    }

    // 如果有差异，输出详细信息
    if !differences.is_empty() {
        eprintln!("发现 {} 行不一致:", differences.len());
        for (line_num, our_line, system_line) in &differences {
            eprintln!("  第 {} 行:", line_num);
            eprintln!("    重构版本: {:?}", our_line);
            eprintln!("    原生版本: {:?}", system_line);
        }
    }

    // 断言没有差异
    assert!(
        differences.is_empty(),
        "发现 {} 行输出与系统命令不一致",
        differences.len()
    );
});

// 测试 -a -N 组合输出格式正确（每行只有参数名，没有值）
// _需求: 18.2_
basic_test!(test_display_all_a_upper_n_option_format, {
    let result = run_sysctl_command(&["-a", "-N"]);

    // 验证命令成功执行
    assert!(result.is_success(), "sysctl -a -N 应该成功执行");

    // 验证输出不为空
    assert!(!result.stdout.is_empty(), "sysctl -a -N 输出不应为空");

    // 验证每行都不包含 " = " 分隔符（因为 -N 只显示名称）
    for line in result.stdout.lines() {
        // 跳过空行
        if line.is_empty() {
            continue;
        }

        // 每行不应该包含 " = " 分隔符
        assert!(
            !line.contains(" = "),
            "-N 选项输出不应包含 ' = ' 分隔符: {:?}",
            line
        );

        // 参数名应该是有效的格式（包含点号分隔的路径）
        assert!(
            line.contains('.') || !line.contains('/'),
            "参数名格式应该使用点号分隔: {:?}",
            line
        );
    }
});

// 测试 -a -N 与 -aN 组合形式一致
// _需求: 18.2_
basic_test!(test_display_all_a_upper_n_combined_option, {
    let result_separate = run_sysctl_command(&["-a", "-N"]);
    let result_combined = run_sysctl_command(&["-aN"]);

    // 退出码应该一致
    assert_eq!(
        result_separate.exit_code, result_combined.exit_code,
        "-a -N 和 -aN 的退出码应该一致"
    );

    // 输出应该完全一致
    assert_eq!(
        result_separate.stdout, result_combined.stdout,
        "-a -N 和 -aN 输出应该一致"
    );
});

// 测试 -a -N 输出的参数名是 -a 输出参数名的子集（去重后）
// 注意：-a 模式下多行值参数会输出多次参数名，而 -a -N 模式下只输出一次
// _需求: 18.2_
basic_test!(test_display_all_a_upper_n_names_match_a_option, {
    let result_a = run_sysctl_command(&["-a"]);
    let result_a_n = run_sysctl_command(&["-a", "-N"]);

    // 从 -a 输出中提取参数名（去重）
    let names_from_a: std::collections::HashSet<&str> = result_a
        .stdout
        .lines()
        .filter(|line| line.contains(" = "))
        .map(|line| line.split(" = ").next().unwrap_or(""))
        .collect();

    // -a -N 输出的每行就是参数名
    let names_from_a_n: std::collections::HashSet<&str> = result_a_n.stdout.lines().collect();

    // -a -N 输出的参数名应该是 -a 输出参数名的子集
    // 注意：-a -N 可能包含一些 -a 模式下无法读取的参数（如 stable_secret）
    // 所以我们只检查 -a 输出的参数名是否都在 -a -N 中
    let missing_in_a_n: Vec<&&str> = names_from_a
        .iter()
        .filter(|name| !names_from_a_n.contains(*name))
        .collect();

    assert!(
        missing_in_a_n.is_empty(),
        "-a 输出的参数名应该都在 -a -N 输出中\n\
         缺失的参数名: {:?}\n\
         -a 提取的参数名数量（去重后）: {}\n\
         -a -N 输出的参数名数量: {}",
        missing_in_a_n,
        names_from_a.len(),
        names_from_a_n.len()
    );
});
