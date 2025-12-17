//! kill 命令库
//!
//! 本库提供了发送信号到进程的功能，实现了 POSIX kill 命令的核心功能。
//!
//! # 模块
//!
//! - [`cli`][]: 命令行参数解析（使用 clap derive 宏）
//! - [`config`][]: 运行时配置管理
//! - [`types`][]: 核心类型定义（信号、目标、操作等）
//! - [`error`][]: 错误类型定义
//! - [`signal`][]: 信号处理和解析功能
//! - [`formatter`][]: 输出格式化功能
//! - [`runner`][]: 程序运行器
//! - [`sender`][]: 信号发送功能
//! - [`lookup`][]: 进程名称查找功能
//!
//! # 示例
//!
//! ```no_run
//! use kill::types::{Signal, StandardSignal, Target};
//! use kill::signal::SignalParser;
//!
//! // 创建信号
//! let signal = Signal::Standard(StandardSignal::SIGTERM);
//!
//! // 创建目标
//! let target = Target::Process(1234);
//!
//! // 解析信号字符串
//! let parser = SignalParser::new();
//! // let sig = parser.parse("SIGTERM").unwrap();
//! ```

pub mod cli;
pub mod config;
pub mod error;
pub mod formatter;
pub mod lookup;
pub mod runner;
pub mod sender;
pub mod signal;
pub mod types;

pub use cli::Cli;
pub use config::Config;
pub use error::{KillError, Result};
pub use runner::Runner;
