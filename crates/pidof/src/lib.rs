//! pidof - 查找正在运行的程序的进程 ID
//!
//! 本 crate 提供了 pidof 命令的核心功能实现，用于根据程序名查找匹配的进程 ID。
//! 完全对齐 procps-ng 4.0.5 的 pidof 行为。
//!
//! # 模块结构
//!
//! - [`cli`] - 命令行参数解析
//! - [`config`] - 运行时配置
//! - [`types`] - 核心类型定义
//! - [`error`] - 错误处理
//! - [`collector`] - 进程采集模块
//! - [`runner`] - 主运行逻辑协调器
//! - [`matcher`] - 进程名匹配逻辑
//! - [`formatter`] - 输出格式化
//!
//! # 示例
//!
//! ```no_run
//! use pidof::{cli, config::Config, runner::Runner};
//!
//! // 解析命令行参数
//! let cli_args = cli::parse();
//!
//! // 转换为 Config
//! let config = Config::from_cli(&cli_args).unwrap();
//!
//! // 创建 Runner 并执行查找
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod matcher;
pub mod runner;
pub mod types;

// 重新导出常用类型
pub use collector::ProcessCollector;
pub use config::Config;
pub use error::{PidofError, Result};
pub use formatter::OutputFormatter;
pub use matcher::ProcessMatcher;
pub use runner::Runner;
pub use types::MatchResult;
