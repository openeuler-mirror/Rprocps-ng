//! pgrep - 根据名称和其他属性查找进程
//!
//! 本 crate 实现了 procps-ng pgrep 命令的 Rust 版本，提供根据进程名、
//! 命令行、用户、终端等属性查找进程的功能。
//!
//! # 功能特性
//!
//! - 正则表达式匹配进程名或完整命令行
//! - 支持精确匹配和忽略大小写匹配
//! - 多种过滤条件：用户、组、终端、父进程、会话、运行状态等
//! - 命名空间和 cgroup v2 过滤
//! - PID 文件支持（含锁定检查）
//! - 多种输出格式：仅 PID、PID+进程名、PID+命令行、计数
//! - lightweight 模式列出所有线程
//!
//! # 模块结构
//!
//! | 模块 | 职责 |
//! |------|------|
//! | [`cli`] | 命令行参数解析（基于 clap） |
//! | [`config`] | 运行时配置构建 |
//! | [`types`] | 核心类型定义 |
//! | [`error`] | 错误类型定义 |
//! | [`collector`] | 进程数据采集（基于 libproc） |
//! | [`matcher`] | 进程匹配逻辑 |
//! | [`formatter`] | 输出格式化 |
//! | [`pidfile`] | PID 文件处理 |
//! | [`runner`] | 主运行逻辑协调 |
//!
//! # 使用示例
//!
//! ```no_run
//! use pgrep::cli::{self, ParseResult};
//! use pgrep::runner::Runner;
//!
//! let result = cli::parse().unwrap();
//! match result {
//!     ParseResult::Help => cli::print_help(),
//!     ParseResult::Config(config) => {
//!         let runner = Runner::new(*config).unwrap();
//!         std::process::exit(runner.run());
//!     }
//! }
//! ```
//!
//! # 退出码
//!
//! - `0`: 找到匹配进程
//! - `1`: 未找到匹配进程
//! - `2`: 语法错误
//! - `3`: 致命错误
//!
//! # 兼容性
//!
//! 本实现与 procps-ng pgrep 保持命令行参数和输出格式的完全兼容。

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod matcher;
pub mod pidfile;
pub mod runner;
pub mod types;

// 重新导出常用类型，方便外部使用
pub use cli::Cli;
pub use collector::ProcessCollector;
pub use config::Config;
pub use error::PgrepError;
pub use formatter::PgrepFormatter;
pub use matcher::{ProcessInfo, ProcessMatcher};
pub use runner::Runner;
pub use types::{MatchMode, MatchResult, OutputFormat, ProcessFilter, SelectMode};
