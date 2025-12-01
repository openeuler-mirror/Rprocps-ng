//! 信号列表兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在信号列表功能方面的兼容性

#[macro_use]
mod common;

use common::*;

compat_test!(test_list_signals_format, || {
    let args = &["-l"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_list_signals_format",
        args,
        &our_result,
        &system_result,
        "列表命令的退出码应该一致"
    );

    // 验证包含相同的信号名称
    let common_signals = vec!["HUP", "INT", "QUIT", "TERM", "KILL", "USR1", "USR2"];
    for signal in common_signals {
        assert_output_contains(
            &our_result.stdout,
            signal,
            &format!("我们的输出应该包含 {}", signal)
        );
        assert_output_contains(
            &system_result.stdout,
            signal,
            &format!("系统输出应该包含 {}", signal)
        );
    }
    
    assert_success(&our_result, "列出信号应该成功");
    assert_success(&system_result, "系统列出信号应该成功");
});

compat_test!(test_list_signals_table_format, || {
    let args = &["-L"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_list_signals_table_format",
        args,
        &our_result,
        &system_result,
        "表格列表命令的退出码应该一致"
    );

    // 验证包含相同的格式化信号（格式为 " 1 HUP"）
    let formatted_signals = vec![" 1 HUP", " 2 INT", "15 TERM"];
    for signal in formatted_signals {
        assert_output_contains(
            &our_result.stdout,
            signal,
            &format!("我们的输出应该包含 {}", signal)
        );
        assert_output_contains(
            &system_result.stdout,
            signal,
            &format!("系统输出应该包含 {}", signal)
        );
    }
    
    assert_success(&our_result, "表格格式列出信号应该成功");
    assert_success(&system_result, "系统表格格式列出信号应该成功");
});

compat_test!(test_query_signal_by_number, || {
    let test_signals = vec!["1", "2", "9", "15"];

    for signal_num in test_signals {
        let args = &["-l", signal_num];
        let our_result = run_kill_command(args);
        let system_result = run_system_kill_command(args)
            .expect("System kill command should be available");

        assert_results_compatible_with_log(
            &format!("test_query_signal_by_number_{}", signal_num),
            args,
            &our_result,
            &system_result,
            &format!("查询信号 {} 的退出码应该一致", signal_num)
        );

        // 验证信号名称一致性
        if our_result.is_success() && system_result.is_success() {
            let our_name = our_result.stdout.trim();
            let system_name = system_result.stdout.trim();
            
            // 移除可能的 SIG 前缀进行比较
            let our_core = our_name.trim_start_matches("SIG");
            let system_core = system_name.trim_start_matches("SIG");
            
            assert_eq!(
                our_core, system_core,
                "信号 {} 的核心名称应该一致", signal_num
            );
        }
    }
});

compat_test!(test_query_signal_by_name, || {
    let test_signals = vec!["TERM", "KILL", "HUP", "INT"];

    for signal_name in test_signals {
        let args = &["-l", signal_name];
        let our_result = run_kill_command(args);
        let system_result = run_system_kill_command(args)
            .expect("System kill command should be available");

        assert_results_compatible_with_log(
            &format!("test_query_signal_by_name_{}", signal_name),
            args,
            &our_result,
            &system_result,
            &format!("查询信号 {} 的退出码应该一致", signal_name)
        );
        
        // 验证输出一致性（原生 kill -l TERM 返回 TERM，不是数字）
        if our_result.is_success() && system_result.is_success() {
            assert_eq!(
                our_result.stdout.trim(),
                system_result.stdout.trim(),
                "信号名称查询的输出应该一致"
            );
        }
    }
});

compat_test!(test_list_all_signals_complete, || {
    let result = run_kill_command(&["-l"]);
    
    assert_success(&result, "列出所有信号应该成功");
    
    // 验证输出包含标准 POSIX 信号
    let posix_signals = vec![
        "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT",
        "FPE", "KILL", "SEGV", "PIPE", "ALRM", "TERM"
    ];
    
    for signal in posix_signals {
        assert_output_contains(
            &result.stdout,
            signal,
            &format!("信号列表应该包含 POSIX 信号 {}", signal)
        );
    }
});

compat_test!(test_query_invalid_signal_number, || {
    let args = &["-l", "999"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_query_invalid_signal_number",
        args,
        &our_result,
        &system_result,
        "查询无效信号编号的退出码应该一致"
    );
    
    assert_failure(&our_result, "查询无效信号编号应该失败");
    assert_failure(&system_result, "系统命令查询无效信号编号应该失败");
});

compat_test!(test_query_invalid_signal_name, || {
    let args = &["-l", "INVALID"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_query_invalid_signal_name",
        args,
        &our_result,
        &system_result,
        "查询无效信号名称的退出码应该一致"
    );
    
    assert_failure(&our_result, "查询无效信号名称应该失败");
    assert_failure(&system_result, "系统命令查询无效信号名称应该失败");
});