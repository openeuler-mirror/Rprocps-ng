//! 测试公共模块
//!
//! 提供 kill 兼容性测试所需的共享工具和辅助函数
//!
//! # 模块结构
//!
//! - `runner` - 命令执行器
//! - `assertions` - 断言辅助函数
//! - `process` - 测试进程管理器

mod assertions;
mod process;
mod runner;

// 重新导出 compat-test crate 的核心类型
pub use compat_test::{CommandResult, CommandRunner, CompareMode, Comparator};

// 重新导出子模块的公共 API
pub use assertions::{
    assert_exit_code, assert_failure, assert_output_contains, assert_output_not_contains,
    assert_results_compatible_with_log, assert_success, log_test_comparison, CommandResultExt,
};
pub use process::{TestProcess, TestProcessBatch};
pub use runner::{has_system_kill, run_kill_command, run_system_kill_command};

// ============================================================================
// 测试宏
// ============================================================================

/// 兼容性测试宏
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_kill() {
                eprintln!("跳过兼容性测试：系统没有 /bin/kill 命令");
                return;
            }
            $test_fn();
        }
    };
}

/// 基础测试宏
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_kill_command_basic() {
        let result = run_kill_command(&["--version"]);
        assert!(result.is_success());
        assert!(result.stdout.contains("kill"));
    }

    #[test]
    fn test_command_result_is_success() {
        let result = CommandResult::new(String::new(), String::new(), 0);
        assert!(result.is_success());
        assert!(!result.is_failure());
    }

    #[test]
    fn test_command_result_is_failure() {
        let result = CommandResult::new(String::new(), String::new(), 1);
        assert!(!result.is_success());
        assert!(result.is_failure());
    }

    #[test]
    fn test_has_system_kill() {
        // 这个测试只是确保函数可以调用，不检查结果
        let _ = has_system_kill();
    }
}
