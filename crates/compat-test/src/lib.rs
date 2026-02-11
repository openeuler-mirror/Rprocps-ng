//! procps-ng 工具兼容性测试框架
//!
//! 本 crate 提供了一个简洁的框架，用于测试重新实现的 procps-ng 工具
//! 与系统原生工具之间的兼容性。
//!
//! # 功能特性
//!
//! ## 静态命令测试
//!
//! - **三种对比接口**: compare_all、compare_stdout、compare_stderr
//! - **精确对比**: 所有对比均为精确字符串匹配
//! - **自动日志**: 自动记录测试结果到日志文件
//!
//! ## 动态命令测试
//!
//! - **持续输出捕获**: 捕获动态命令（如 watch、top）的多次输出迭代
//! - **迭代解析**: 自动检测和解析输出迭代边界
//! - **ANSI 序列处理**: 正确处理终端控制序列和屏幕更新
//! - **灵活配置**: 支持时长限制、迭代次数限制和超时控制
//! - **智能比较**: 迭代对应比较，支持时间戳规范化
//!
//! # 使用示例
//!
//! ## 静态命令测试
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
//! ## 动态命令测试
//!
//! ```rust,no_run
//! use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
//! use std::time::Duration;
//!
//! #[test]
//! fn test_watch_command() {
//!     let mut comparator = DynamicComparator::new("watch");
//!     
//!     // 配置捕获参数
//!     let config = CaptureConfig {
//!         max_duration: Duration::from_secs(3),
//!         max_iterations: Some(5),
//!         timeout: Duration::from_secs(10),
//!         iteration_timeout: Duration::from_secs(2),
//!     };
//!     
//!     // 配置比较选项
//!     let options = ComparisonOptions {
//!         ignore_timestamps: true,
//!         normalize_whitespace: false,
//!         custom_normalizer: None,
//!     };
//!     
//!     // 执行动态命令比较
//!     comparator.compare_dynamic(
//!         "test_watch",
//!         &["-n", "1", "date"],
//!         &config,
//!         &options,
//!     );
//! }
//! ```
//!
//! ## 使用默认配置
//!
//! ```rust,no_run
//! use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
//!
//! #[test]
//! fn test_with_defaults() {
//!     let mut comparator = DynamicComparator::new("watch");
//!     
//!     // 使用默认配置
//!     comparator.compare_dynamic(
//!         "test_default",
//!         &["-n", "1", "echo", "hello"],
//!         &CaptureConfig::default(),
//!         &ComparisonOptions::default(),
//!     );
//! }
//! ```
//!
//! ## 自定义规范化函数
//!
//! ```rust,no_run
//! use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
//!
//! #[test]
//! fn test_with_normalizer() {
//!     let mut comparator = DynamicComparator::new("watch");
//!     
//!     // 使用自定义规范化函数
//!     comparator.compare_dynamic_with_normalizer(
//!         "test_normalized",
//!         &["-n", "1", "date"],
//!         &CaptureConfig::default(),
//!         |output| {
//!             // 移除所有数字
//!             output.chars()
//!                 .map(|c| if c.is_numeric() { 'X' } else { c })
//!                 .collect()
//!         },
//!     );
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
