//! ps 命令的 Rust 实现
//!
//! 本库提供了与 procps-ng ps 兼容的进程状态显示功能。
//! ps 是 procps-ng 工具集中最复杂的命令，支持三种参数风格（BSD、UNIX、GNU）、
//! 多种输出格式、进程选择、排序和线程显示等功能。
//!
//! # 架构
//!
//! 本库采用与项目中其他工具（如 slabtop、pmap）一致的扁平模块结构：
//!
//! ```text
//! main.rs → cli.rs → config.rs → runner.rs
//!                                    │
//!                    ┌───────────────┼───────────────┐
//!                    ▼               ▼               ▼
//!               collector.rs    selector.rs     sorter.rs
//!                    │               │               │
//!                    └───────────────┼───────────────┘
//!                                    ▼
//!                               formatter.rs
//!                                    │
//!                                    ▼
//!                                 stdout
//! ```
//!
//! # 模块
//!
//! - [`cli`] - 命令行参数解析，支持 BSD/UNIX/GNU 三种风格
//! - [`config`] - 运行时配置管理，从 CLI 参数构建配置
//! - [`types`] - 核心数据类型定义（ProcessInfo、ProcessState、FormatSpecifier 等）
//! - [`error`] - 错误类型定义，与上游 procps-ng 保持一致的退出码
//! - [`collector`] - 进程数据采集，使用 libproc 库从 /proc 文件系统读取
//! - [`selector`] - 进程选择，根据条件筛选进程
//! - [`sorter`] - 进程排序，支持多级排序和稳定排序
//! - [`formatter`] - 输出格式化，支持多种预定义格式和自定义格式
//! - [`runner`] - 主运行逻辑协调，串联各组件完成命令执行
//!
//! # 示例
//!
//! ## 基本用法
//!
//! ```rust,no_run
//! use ps::{cli, Config, Runner};
//!
//! let cli_args = cli::parse();
//!
//! // 处理帮助选项
//! if let Some(section) = &cli_args.help {
//!     if section.is_empty() {
//!         cli::print_help(None);
//!     } else {
//!         cli::print_help(Some(section));
//!     }
//!     std::process::exit(0);
//! }
//!
//! // 处理版本选项
//! if cli_args.version {
//!     cli::print_version();
//!     std::process::exit(0);
//! }
//!
//! // 构建配置并运行
//! let config = Config::from_cli(&cli_args).expect("配置解析失败");
//! let runner = Runner::new(config);
//! runner.run().expect("运行失败");
//! ```
//!
//! ## 使用各组件
//!
//! ```rust,no_run
//! use ps::collector::Collector;
//! use ps::selector::Selector;
//! use ps::sorter::Sorter;
//! use ps::formatter::Formatter;
//! use ps::config::{SelectionConfig, FormatConfig, OutputConfig};
//! use ps::types::{SortKey, FormatSpecifier};
//!
//! // 采集所有进程
//! let collector = Collector::new();
//! let processes = collector.collect_all().unwrap();
//!
//! // 筛选进程
//! let selection_config = SelectionConfig {
//!     all: true,
//!     ..Default::default()
//! };
//! let selector = Selector::new(selection_config);
//! let mut processes = selector.select(processes);
//!
//! // 排序进程
//! let sorter = Sorter::new(vec![SortKey::descending(FormatSpecifier::Pcpu)]);
//! sorter.sort(&mut processes);
//!
//! // 格式化输出
//! let formatter = Formatter::new(
//!     FormatConfig::default(),
//!     OutputConfig::default(),
//! ).unwrap();
//! let output = formatter.format(&processes);
//! println!("{}", output);
//! ```
//!
//! # 兼容性
//!
//! 本实现与原生 procps-ng ps 保持完全兼容：
//! - 支持所有命令行选项
//! - 输出格式（列名、列宽、对齐）与原生一致
//! - 退出码与原生一致（0: 成功, 1: 一般错误, 2: 参数错误）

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

// 重新导出常用类型，方便外部使用
pub use config::{
    Config, FormatConfig, FormatStyle, OutputConfig, SelectionConfig, SortConfig, ThreadsConfig,
};
pub use error::{PsError, Result};
pub use runner::Runner;
pub use types::{
    Alignment, FormatPersonality, FormatSpecifier, ProcessInfo, ProcessState, SortKey,
};
