//! ps 命令的 Rust 实现
//!
//! 本库提供了与 procps-ng ps 兼容的进程状态显示功能。
//!
//! # 模块
//!
//! - `cli` - 命令行参数解析
//! - `config` - 运行时配置管理
//! - `types` - 核心数据类型定义
//! - `error` - 错误类型定义
//! - `collector` - 进程数据采集
//! - `selector` - 进程选择
//! - `sorter` - 进程排序
//! - `formatter` - 输出格式化
//! - `runner` - 主运行逻辑协调
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::{cli, Config, Runner};
//!
//! let cli_args = cli::parse();
//! if cli_args.help.is_some() {
//!     cli::print_help(cli_args.help.as_deref());
//!     return;
//! }
//! if cli_args.version {
//!     cli::print_version();
//!     return;
//! }
//! let config = Config::from_cli(&cli_args).expect("配置解析失败");
//! let runner = Runner::new(config);
//! runner.run().expect("运行失败");
//! ```

// 公开模块
pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod selector;
pub mod sorter;
pub mod types;

// 重新导出常用类型
pub use config::Config;
pub use error::{PsError, Result};
pub use runner::Runner;
pub use types::{FormatSpecifier, ProcessInfo, ProcessState, SortKey};
