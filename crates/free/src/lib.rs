//! free 命令库
//!
//! 提供内存信息收集和格式化功能，用于显示系统内存使用情况。
//!
//! # 模块结构
//!
//! - [`cli`] - 命令行参数解析
//! - [`config`] - 运行时配置
//! - [`types`] - 核心类型定义
//! - [`error`] - 错误类型
//! - [`collector`] - 数据采集
//! - [`formatter`] - 输出格式化
//! - [`runner`] - 运行器
//!
//! # 示例
//!
//! ```no_run
//! use free::config::Config;
//! use free::runner::Runner;
//!
//! let config = Config::default();
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod types;

// 重新导出常用类型
pub use cli::Cli;
pub use collector::MemoryCollector;
pub use config::Config;
pub use error::FreeError;
pub use formatter::FreeFormatter;
pub use runner::Runner;
pub use types::{CommitStats, LowHighStats, MemoryInfo, MemoryStats, RunMode, Unit, WideStats};
