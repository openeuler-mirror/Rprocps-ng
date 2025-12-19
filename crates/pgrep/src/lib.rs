//! pgrep 命令库
//!
//! 本库提供了根据名称和其他属性查找进程的功能，实现了 procps-ng pgrep 命令的核心功能。
//!
//! # 模块
//!
//! - [`types`] - 核心类型定义（匹配模式、输出格式、过滤条件等）
//! - [`error`] - 错误类型定义
//! - [`config`] - 运行时配置
//! - [`cli`] - 命令行参数解析
//! - [`matcher`] - 进程匹配功能
//! - [`collector`] - 进程数据采集
//! - [`formatter`] - 输出格式化功能
//! - [`runner`] - 程序运行器
//!
//! # 示例
//!
//! ```no_run
//! use pgrep::cli::{self, ParseResult};
//! use pgrep::runner::Runner;
//!
//! // 解析命令行参数
//! match cli::parse().unwrap() {
//!     ParseResult::Help => {
//!         cli::print_help();
//!     }
//!     ParseResult::Config(config) => {
//!         // 创建运行器并执行
//!         let runner = Runner::new(*config).unwrap();
//!         let exit_code = runner.run();
//!     }
//! }
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod matcher;
pub mod pidfile;
pub mod runner;
pub mod types;
