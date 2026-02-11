//! procps-ng 工具兼容性测试框架
//!
//! 本 crate 提供了一个简洁的框架，用于测试重新实现的 procps-ng 工具
//! 与系统原生工具之间的兼容性。
//!
//! # 功能特性
//!
//! - **三种对比接口**: compare_all、compare_stdout、compare_stderr
//! - **精确对比**: 所有对比均为精确字符串匹配
//! - **自动日志**: 自动记录测试结果到日志文件
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use compat_test::Comparator;
//!
//! #[test]
//! fn test_help() {
//!     let mut comparator = Comparator::new("free");
//!     comparator.compare_all("test_help", &["--help"]);
//! }
//! ```
//!
//! # 日志文件
//!
//! 测试日志保存在 `target/compat-logs/{tool_name}_compat.log`

// 模块声明
mod command;
mod comparator;
mod logger;
mod result;
mod dynamic_result;
mod iteration_parser;
mod dynamic_command;
mod dynamic_comparator;

// 重新导出核心类型
pub use command::{CommandResult, CommandRunner};
pub use comparator::Comparator;
pub use logger::TestLogger;
pub use result::CompareResult;
pub use dynamic_result::{
    CaptureConfig, ComparisonOptions, DynamicCommandError, DynamicCommandResult, OutputIteration,
    defaults,
};
pub use iteration_parser::{IterationBoundary, IterationParser};
pub use dynamic_command::DynamicCommandRunner;
pub use dynamic_comparator::{DynamicComparator, DynamicCompareResult, IterationComparison};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_api() {
        // 测试公共 API 可访问性
        let _ = Comparator::new("test");
        let _ = CommandRunner::new("test");
        let _ = TestLogger::new("test_api");
    }
}
