//! kill - 向进程发送信号的命令行工具
//!
//! 本 crate 提供了与 util-linux kill 兼容的信号发送功能，
//! 支持向进程或进程组发送标准信号和实时信号。
//!
//! # 模块
//!
//! - [`cli`] - 命令行参数解析（使用 clap derive 宏）
//! - [`config`] - 运行时配置管理
//! - [`types`] - 核心类型定义（信号、目标、操作等）
//! - [`error`] - 错误类型定义（使用 thiserror）
//! - [`signal`] - 信号处理和解析功能
//! - [`formatter`] - 输出格式化功能
//! - [`runner`] - 主运行逻辑协调
//!
//! # 功能特性
//!
//! - 向进程发送信号（支持 PID、进程组）
//! - 列出所有可用信号（表格格式、单行格式）
//! - 查询特定信号的信息（名称<->编号转换）
//! - 支持标准信号（1-31）和实时信号（32-64）
//! - 支持 sigqueue 发送带数据的信号
//! - 支持超时后发送后续信号
//!
//! # 示例
//!
//! ```no_run
//! use kill::{Config, Runner};
//! use kill::types::{Signal, StandardSignal, Target, Operation};
//!
//! // 创建配置
//! let mut config = Config::default();
//! config.targets.push(Target::Process(1234));
//! config.signal = Signal::Standard(StandardSignal::SIGTERM);
//!
//! // 创建并运行 Runner
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```
//!
//! # 信号解析示例
//!
//! ```
//! use kill::signal::SignalParser;
//!
//! let parser = SignalParser::new();
//!
//! // 解析信号名称
//! let sig = parser.parse("TERM").unwrap();
//! assert_eq!(sig.number(), 15);
//!
//! // 解析带 SIG 前缀的名称
//! let sig = parser.parse("SIGKILL").unwrap();
//! assert_eq!(sig.number(), 9);
//!
//! // 解析信号编号
//! let sig = parser.parse("9").unwrap();
//! assert_eq!(sig.short_name(), "KILL");
//! ```

pub mod cli;
pub mod config;
pub mod error;
pub mod formatter;
pub mod lookup;
pub mod runner;
pub mod signal;
pub mod types;

// 重新导出常用类型，方便外部使用
pub use config::Config;
pub use error::{KillError, Result};
pub use runner::Runner;
