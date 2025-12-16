//! pkill 命令库
//!
//! 本库提供了根据名称和其他属性向进程发送信号的功能，
//! 实现了 procps-ng pkill 命令的核心功能。
//!
//! # 概述
//!
//! pkill 是用于根据模式向进程发送信号的命令行工具。它复用 pgrep crate 的
//! 进程匹配逻辑，仅在最终操作上有所不同（发送信号 vs 输出 PID）。
//!
//! # 模块
//!
//! - [`types`]: 核心类型定义（信号等）
//! - [`error`]: 错误类型定义
//! - [`config`]: 运行时配置
//! - [`cli`]: 命令行参数解析
//! - [`signal`]: 信号发送功能
//! - [`runner`]: 程序运行器
//!
//! # 示例
//!
//! ```no_run
//! use pkill::cli;
//! use pkill::runner::Runner;
//!
//! // 解析命令行参数
//! let config = cli::parse().unwrap();
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config).unwrap();
//! let exit_code = runner.run();
//! ```
//!
//! # 依赖关系
//!
//! - `pgrep`: 复用进程匹配逻辑（types, matcher, collector）
//! - `libproc`: 进程信息采集（通过 pgrep）

pub mod cli;
pub mod config;
pub mod error;
pub mod runner;
pub mod signal;
pub mod types;
