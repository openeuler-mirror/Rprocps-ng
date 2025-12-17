//! slabtop - 内核 slab 缓存实时监控工具
//!
//! 本 crate 提供了与 procps-ng slabtop 兼容的内核 slab 缓存监控功能。
//! 支持交互模式和一次性模式。
//!
//! # 模块
//!
//! - `cli` - 命令行参数解析
//! - `config` - 运行时配置管理
//! - `types` - 核心数据类型定义
//! - `error` - 错误类型定义
//! - `collector` - slab 数据采集
//! - `formatter` - 输出格式化
//! - `runner` - 主运行逻辑协调
//!
//! # 示例
//!
//! ```rust,no_run
//! use slabtop::{cli, Config, runner::Runner};
//!
//! let cli_args = cli::parse();
//! if cli_args.help {
//!     cli::print_help();
//!     return;
//! }
//! if cli_args.version {
//!     cli::print_version();
//!     return;
//! }
//! let config = Config::from_cli(&cli_args).expect("配置解析失败");
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

// 公开模块
pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod types;
pub mod ui;

// 重新导出常用类型
pub use config::Config;
pub use error::{Result, SlabtopError};
pub use runner::Runner;
pub use types::{RunMode, SlabSummary, SortKey};
