//! snice - 按条件调整进程优先级
//!
//! 本库提供了按条件调整进程优先级的功能，实现了 procps-ng snice 命令的核心功能。
//! snice 与 skill 共享大部分代码，仅在最终操作上有所不同（调整优先级 vs 发送信号）。
//!
//! # 功能概述
//!
//! - 按用户选择进程并调整优先级
//! - 按终端选择进程并调整优先级
//! - 按命令选择进程并调整优先级
//! - 按 PID 选择进程并调整优先级
//! - 支持详细输出模式和交互确认模式
//!
//! # 模块
//!
//! - [`cli`][]: 命令行参数解析（使用 clap derive）
//! - [`config`][]: 运行时配置
//! - [`error`][]: 错误类型定义
//! - [`renice`]: 优先级调整功能（使用 libc 系统调用）
//! - [`runner`][]: 程序运行器
//! - [`types`]: 核心类型定义（Nice 值常量，复用 skill 的选择条件等）
//!
//! # 复用 skill 模块
//!
//! snice 复用 skill 的以下模块：
//! - `skill::collector::ProcessCollector`: 进程数据采集
//! - `skill::matcher::ProcessMatcher`: 进程匹配功能
//! - `skill::types::{SelectCriteria, MatchedProcess}`: 核心类型
//!
//! # Nice 值
//!
//! nice 值范围为 -20（最高优先级）到 19（最低优先级）：
//! - 正值：降低进程优先级（任何用户都可以对自己的进程执行）
//! - 负值：提高进程优先级（需要 root 权限或 CAP_SYS_NICE 能力）
//! - 默认值：4（与原生 procps-ng snice 一致）
//!
//! # 使用示例
//!
//! ## 命令行使用
//!
//! ```bash
//! # 将用户 user1 的所有进程优先级降低 4（默认值）
//! snice -u user1
//!
//! # 将终端 pts/0 的所有进程优先级降低 10
//! snice -n 10 -t pts/0
//!
//! # 将命令 bash 的所有进程优先级提高 5（需要权限）
//! snice -n -5 -c bash
//!
//! # 传统语法
//! snice +10 root
//! ```
//!
//! ## 库使用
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
//!
//! ## 直接使用 Renicer
//!
//! ```no_run
//! use snice::renice::Renicer;
//!
//! // 获取当前进程的优先级
//! let pid = std::process::id() as i32;
//! let current_nice = Renicer::get_priority(pid).unwrap();
//! println!("当前 nice 值: {}", current_nice);
//!
//! // 调整优先级（增加 nice 值，降低优先级）
//! Renicer::renice(pid, 10).unwrap();
//! ```
//!
//! # 退出码
//!
//! - `0`: 成功调整优先级
//! - `1`: 发生错误（无效参数、权限拒绝、进程不存在等）
//!
//! # 兼容性
//!
//! 本实现严格对齐原生 procps-ng snice 的行为：
//! - 命令行参数格式
//! - 输出格式
//! - 退出码

pub mod cli;
pub mod config;
pub mod error;
pub mod renice;
pub mod runner;
pub mod types;

// 重新导出常用类型，方便使用
pub use config::Config;
pub use error::SniceError;
pub use renice::{ReniceResult, Renicer};
pub use runner::Runner;
pub use types::{clamp_nice, is_valid_nice, MatchedProcess, SelectCriteria};
pub use types::{NICE_DEFAULT, NICE_MAX, NICE_MIN};
