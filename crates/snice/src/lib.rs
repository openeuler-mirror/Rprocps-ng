//! snice 命令库
//!
//! 本库提供了按条件调整进程优先级的功能，实现了 procps-ng snice 命令的核心功能。
//! snice 与 skill 共享大部分代码，仅在最终操作上有所不同（调整优先级 vs 发送信号）。
//!
//! # 模块
//!
//! - [`types`]: 核心类型定义（Nice 值常量，复用 skill 的选择条件等）
//! - [`error`]: 错误类型定义
//! - [`config`]: 运行时配置
//! - [`cli`]: 命令行参数解析
//! - [`renice`]: 优先级调整功能
//! - [`runner`]: 程序运行器
//!
//! # 复用 skill 模块
//!
//! snice 复用 skill 的以下模块：
//! - `skill::collector::ProcessCollector`: 进程数据采集
//! - `skill::matcher::ProcessMatcher`: 进程匹配功能
//! - `skill::types::{SelectCriteria, MatchedProcess}`: 核心类型
//!
//! # 示例
//!
//! ```no_run
//! use snice::cli;
//! use snice::runner::Runner;
//!
//! // 解析命令行参数
//! let config = cli::parse().unwrap();
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

pub mod cli;
pub mod config;
pub mod error;
pub mod renice;
pub mod runner;
pub mod types;
