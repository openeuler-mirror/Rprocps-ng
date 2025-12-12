//! skill 命令库
//!
//! 本库提供了按条件向进程发送信号的功能，实现了 procps-ng skill 命令的核心功能。
//!
//! # 模块
//!
//! - [`types`]: 核心类型定义（选择条件、信号、匹配进程等）
//! - [`error`]: 错误类型定义
//! - [`config`]: 运行时配置
//! - [`cli`]: 命令行参数解析
//! - [`matcher`]: 进程匹配功能
//! - [`collector`]: 进程数据采集
//! - [`signal`]: 信号发送功能
//! - [`runner`]: 程序运行器
//!
//! # 示例
//!
//! ```no_run
//! use skill::cli;
//! use skill::runner::Runner;
//!
//! // 解析命令行参数
//! let config = cli::parse().unwrap();
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod matcher;
pub mod runner;
pub mod signal;
pub mod types;
