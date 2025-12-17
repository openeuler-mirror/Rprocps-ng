//! procps-ng 工具兼容性测试框架
//!
//! 本 crate 提供了一个全面的框架，用于测试重新实现的 procps-ng 工具
//! 与系统原生工具之间的兼容性。
//!
//! # 功能特性
//!
//! - **六种对比模式**: 标准输出完全/过滤对比、标准错误完全/过滤对比、退出码对比、交互模式对比
//! - **灵活的过滤规则**: 支持自定义正则表达式过滤动态值
//! - **通用过滤规则**: 预定义时间、PID、负载、内存等常用过滤规则
//! - **工具专用规则**: 通过 ToolFilterRules trait 支持各工具定义专用规则
//! - **Builder 模式**: 灵活构建对比器
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use compat_test::{Comparator, CompareMode, CommandRunner, FilterRule};
//!
//! // 创建命令运行器
//! let runner = CommandRunner::new("w");
//!
//! // 创建对比器（使用 builder 模式）
//! let comparator = Comparator::builder()
//!     .with_time_rules()
//!     .with_load_average()
//!     .build();
//!
//! // 运行命令并对比
//! let our = runner.run_our(&["-s"]);
//! if let Some(system) = runner.run_system(&["-s"]) {
//!     let result = comparator.compare(
//!         &our,
//!         &system,
//!         &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
//!     );
//!     assert!(result.is_success());
//! }
//! ```

// 模块声明
mod command;
mod comparator;
mod compare_mode;
mod filter;
mod interactive;
mod logger;
mod result;

// 工具专用模块
pub mod tools;

// 重新导出核心类型
pub use command::{CommandResult, CommandRunner};
pub use comparator::{Comparator, ComparatorBuilder};
pub use compare_mode::CompareMode;
pub use filter::{CommonFilterRules, FilterRule, FilterRules, ToolFilterRules};
pub use interactive::{InteractiveRunner, KeyEvent, KeySequence, SpecialKey};
pub use logger::TestLogger;
pub use result::{CompareResult, SingleCompareResult};

// 重新导出 regex crate 供工具使用
pub use regex;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_public_api() {
        // 测试公共 API 可访问性
        let _ = CompareMode::StdoutExact;
        let _ = CompareMode::StdoutFiltered;
        let _ = CompareMode::StderrExact;
        let _ = CompareMode::StderrFiltered;
        let _ = CompareMode::ExitCode;
        let _ = CompareMode::Interactive;

        let _ = Comparator::exact();
        let _ = Comparator::builder();

        let _ = FilterRule::new("test", r"\d+", "<NUM>");
        let _ = CommonFilterRules::time_rules();
        let _ = CommonFilterRules::pid_rules();
        let _ = CommonFilterRules::load_rules();
        let _ = CommonFilterRules::memory_rules();

        let _ = CommandRunner::new("test");

        // 测试 TestLogger 可访问性
        let _ = TestLogger::new("test_api");

        // 测试交互模式 API 可访问性
        let _ = InteractiveRunner::new();
        let _ = KeyEvent::char('q');
        let _ = KeyEvent::special(SpecialKey::Enter);
        let _ = KeyEvent::wait(Duration::from_millis(100));
        let _ = SpecialKey::Up;
        let _ = SpecialKey::Down;
    }
}
