//! procps-ng 工具兼容性测试框架
//!
//! 本 crate 提供了一个简洁的框架，用于测试重新实现的 procps-ng 工具
//! 与系统原生工具之间的兼容性。
//!
//! # 功能特性
//!
//! - **三种对比接口**: compare_all、compare_stdout、compare_stderr
//! - **精确对比**: 所有对比均为精确字符串匹配
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use compat_test::{Comparator, CommandRunner};
//!
//! // 创建命令运行器
//! let runner = CommandRunner::new("w");
//!
//! // 创建对比器
//! let comparator = Comparator::new();
//!
//! // 运行命令并对比
//! let our = runner.run_our(&["-s"]);
//! if let Some(system) = runner.run_system(&["-s"]) {
//!     let result = comparator.compare_all(&our, &system);
//!     assert!(result.is_success());
//! }
//! ```

// 模块声明
mod command;
mod comparator;
mod logger;
mod result;

// 重新导出核心类型
pub use command::{CommandResult, CommandRunner};
pub use comparator::Comparator;
pub use logger::TestLogger;
pub use result::CompareResult;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_api() {
        // 测试公共 API 可访问性
        let _ = Comparator::new();
        let _ = CommandRunner::new("test");
        let _ = TestLogger::new("test_api");
    }

    #[test]
    fn test_comparator_methods() {
        let comparator = Comparator::new();
        let our = CommandResult::new("out".to_string(), "err".to_string(), 0);
        let system = CommandResult::new("out".to_string(), "err".to_string(), 0);

        // 测试三种对比方法
        let result = comparator.compare_all(&our, &system);
        assert!(result.is_success());

        let result = comparator.compare_stdout(&our, &system);
        assert!(result.is_success());

        let result = comparator.compare_stderr(&our, &system);
        assert!(result.is_success());
    }
}
