//! pkill - 根据名称和其他属性向进程发送信号
//!
//! 本 crate 提供了与 procps-ng pkill 兼容的进程信号发送功能。
//! 支持多种进程匹配方式和过滤条件。
//!
//! # 概述
//!
//! pkill 是用于根据模式向进程发送信号的命令行工具。它复用 pgrep crate 的
//! 进程匹配逻辑，仅在最终操作上有所不同（发送信号 vs 输出 PID）。
//!
//! # 模块
//!
//! - [`cli`] - 命令行参数解析
//! - [`config`] - 运行时配置管理
//! - [`types`] - 核心数据类型定义（信号、匹配模式、选择模式等）
//! - [`error`] - 错误类型定义和退出码常量
//! - [`signal`] - 信号发送功能
//! - [`runner`] - 主运行逻辑协调
//!
//! # 示例
//!
//! ## 基本用法
//!
//! ```rust,no_run
//! use pkill::{cli, Config, Runner};
//!
//! // 解析命令行参数
//! let config = cli::parse().expect("参数解析失败");
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config).expect("创建运行器失败");
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```
//!
//! ## 使用信号类型
//!
//! ```rust
//! use pkill::Signal;
//!
//! // 从名称解析信号
//! let sig = Signal::from_name("TERM").unwrap();
//! assert_eq!(sig.number, 15);
//!
//! // 从编号解析信号
//! let sig = Signal::from_number(9).unwrap();
//! assert_eq!(sig.name, "KILL");
//!
//! // 解析信号规范（名称或编号）
//! let sig = Signal::parse("SIGKILL").unwrap();
//! assert_eq!(sig.number, 9);
//! ```
//!
//! ## 使用信号发送器
//!
//! ```rust,no_run
//! use pkill::{Signal, SignalSender};
//!
//! let sender = SignalSender::new();
//! let signal = Signal::from_name("TERM").unwrap();
//!
//! // 发送信号到指定进程
//! match sender.send(1234, signal) {
//!     Ok(()) => println!("信号发送成功"),
//!     Err(e) => eprintln!("发送失败: {}", e),
//! }
//! ```
//!
//! # 退出码
//!
//! pkill 使用以下退出码（与 procps-ng 一致）：
//!
//! | 退出码 | 含义 |
//! |--------|------|
//! | 0 | 成功发送信号到至少一个进程 |
//! | 1 | 未找到匹配进程 |
//! | 2 | 语法错误或无效参数 |
//! | 3 | 致命错误 |
//!
//! # 架构
//!
//! pkill 遵循与项目其他工具（如 slabtop）相同的模块结构：
//!
//! ```text
//! cli.rs      → 命令行参数解析（使用 clap）
//! config.rs   → 运行时配置管理
//! types.rs    → 核心数据类型定义
//! error.rs    → 错误类型和退出码
//! signal.rs   → 信号发送功能
//! runner.rs   → 主运行逻辑协调
//! ```
//!
//! # 依赖关系
//!
//! - `pgrep`: 复用进程匹配逻辑（types, matcher, collector）
//! - `libproc`: 进程信息采集（通过 pgrep）
//! - `libc`: 系统调用（kill, sigqueue）

// 公开模块
pub mod cli;
pub mod config;
pub mod error;
pub mod runner;
pub mod signal;
pub mod types;

// 重新导出常用类型，方便外部使用
pub use config::Config;
pub use error::{exit_code, PkillError, Result};
pub use runner::Runner;
pub use signal::SignalSender;
pub use types::{MatchMode, ProcessFilter, SelectMode, Signal};
