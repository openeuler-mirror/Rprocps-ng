//! Uptime 工具库
//!
//! 本库提供了 uptime 命令的核心功能，用于显示系统运行时间、
//! 登录用户数和系统负载信息。
//!
//! # 模块
//!
//! - `cli`: 命令行参数解析
//! - `config`: 配置管理
//! - `collector`: 数据采集
//! - `formatter`: 输出格式化
//! - `runner`: 主运行逻辑
//! - `types`: 类型定义
//! - `error`: 错误处理
//!
//! # 示例
//!
//! ```rust,no_run
//! use uptime::{cli, config, runner};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 解析命令行参数
//! let cli_args = cli::parse();
//!
//! // 创建配置
//! let config = config::Config::from_cli(&cli_args);
//!
//! // 运行主逻辑
//! runner::run(&config)?;
//! # Ok(())
//! # }
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod types;
