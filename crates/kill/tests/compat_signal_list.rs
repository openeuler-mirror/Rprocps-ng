//! 信号列表兼容性测试
//!
//! 测试我们的 kill 命令与系统原生 kill 命令在信号列表功能方面的兼容性

mod common;

use common::*;

/// 检查是否应该运行兼容性测试
fn should_run_compatibility_tests() -> bool {
    has_system_kill()
}

/// 跳过测试的宏（如果没有系统 kill 命令）
macro_rules! skip_if_no_system_kill {
    () => {
        if !should_run_compatibility_tests() {
            eprintln!("跳过兼容性测试：系统没有 /bin/kill 命令");
            return;
        }
    };
}

#[test]
fn test_list_signals_format() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["-l"]);
    let system_result = run_system_kill_command(&["-l"]).unwrap();

    // 验证退出码一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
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
}

#[test]
fn test_list_signals_table_format() {
    skip_if_no_system_kill!();

    let our_result = run_kill_command(&["-L"]);
    let system_result = run_system_kill_command(&["-L"]).unwrap();

    // 验证退出码一致
    assert_exit_code(
        our_result.exit_code,
        system_result.exit_code,
        "表格列表命令的退出码应该一致"
    );

    // 验证包含相同的格式化信号
    let formatted_signals = vec!["1) SIGHUP", "2) SIGINT", "15) SIGTERM"];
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
}

#[test]
fn test_query_signal_by_number() {
    skip_if_no_system_kill!();

    let test_signals = vec!["1", "2", "9", "15"];

    for signal_num in test_signals {
        let our_result = run_kill_command(&["-l", signal_num]);
        let system_result = run_system_kill_command(&["-l", signal_num]).unwrap();

        assert_exit_code(
            our_result.exit_code,
            system_result.exit_code,
            &format!("查询信号 {} 的退出码应该一致", signal_num)
        );

        // 输出应该相同或至少包含相同的信号名
        if our_result.stdout.trim() != system_result.stdout.trim() {
            // 如果不完全相同，至少应该包含相同的核心信号名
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
}

#[test]
fn test_query_signal_by_name() {
    skip_if_no_system_kill!();

    let test_signals = vec!["TERM", "KILL", "HUP", "INT"];

    for signal_name in test_signals {
        let our_result = run_kill_command(&["-l", signal_name]);
        let system_result = run_system_kill_command(&["-l", signal_name]).unwrap();

        assert_exit_code(
            our_result.exit_code,
            system_result.exit_code,
            &format!("查询信号 {} 的退出码应该一致", signal_name)
        );
    }
}