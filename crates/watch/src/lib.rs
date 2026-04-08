//! watch 命令库
//!
//! 本库实现了 watch 命令的核心功能，用于周期性执行命令并显示输出。
//!
//! # 快速开始
//!
//! ```no_run
//! use watch::types::Config;
//! use watch::runner::WatchRunner;
//!
//! #[tokio::main(flavor = "current_thread")]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // 创建配置
//!     let mut config = Config::new();
//!     config.command = vec!["date".to_string()];
//!     config.interval = 2.0;
//!
//!     // 验证配置
//!     config.validate()?;
//!
//!     // 创建并运行 watch
//!     let mut runner = WatchRunner::new(config)?;
//!     let exit_code = runner.run().await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # 主要功能
//!
//! - **周期性执行**: 按指定间隔重复执行命令
//! - **实时显示**: 在终端中实时显示命令输出
//! - **差异检测**: 高亮显示输出的变化（临时或永久模式）
//! - **灵活退出**: 支持多种退出条件（错误、变化、无变化等）
//! - **精确计时**: 支持简单间隔和精确间隔两种模式
//! - **颜色控制**: 自动检测或手动控制 ANSI 颜色显示
//!
//! # 模块结构
//!
//! - [`types`] - 核心类型定义（Config, ColorMode, DiffMode 等）
//! - [`cli`] - 命令行参数解析
//! - [`config`] - 配置管理和构建
//! - [`executor`] - 命令执行器（支持 shell 和 exec 模式）
//! - [`display`] - 终端显示管理（标题栏、内容渲染、差异高亮）
//! - [`differ`] - 输出差异检测（逐行和逐字符比较）
//! - [`terminal`] - 终端控制（原始模式、备用屏幕、光标控制）
//! - [`timer`] - 时间间隔控制（简单和精确模式）
//! - [`runner`] - 主运行循环（协调所有组件）
//!
//! # 使用示例
//!
//! ## 基本用法
//!
//! ```no_run
//! use watch::types::Config;
//! use watch::runner::WatchRunner;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut config = Config::new();
//! config.command = vec!["echo".to_string(), "Hello".to_string()];
//! config.interval = 1.0;
//!
//! let mut runner = WatchRunner::new(config)?;
//! runner.run().await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 使用差异检测
//!
//! ```no_run
//! use watch::types::{Config, DiffMode};
//! use watch::runner::WatchRunner;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut config = Config::new();
//! config.command = vec!["date".to_string()];
//! config.interval = 1.0;
//! config.diff_mode = Some(DiffMode::Permanent);  // 永久高亮变化
//!
//! let mut runner = WatchRunner::new(config)?;
//! runner.run().await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 设置退出条件
//!
//! ```no_run
//! use watch::types::{Config, ExitCondition};
//! use watch::runner::WatchRunner;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut config = Config::new();
//! config.command = vec!["echo".to_string(), "test".to_string()];
//! config.interval = 1.0;
//! config.exit_condition = ExitCondition::OnNoChange(3);  // 连续 3 次无变化时退出
//!
//! let mut runner = WatchRunner::new(config)?;
//! runner.run().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # 更多示例
//!
//! 查看 `examples/` 目录获取更多使用示例：
//! - `basic_usage.rs` - 基本用法
//! - `with_options.rs` - 配置选项
//! - `diff_mode.rs` - 差异检测
//! - `exit_conditions.rs` - 退出条件

pub mod cli;
pub mod config;
pub mod differ;
pub mod display;
pub mod executor;
pub mod runner;
pub mod terminal;
pub mod timer;
pub mod types;
