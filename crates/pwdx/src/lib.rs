//! pwdx - 显示进程工作目录的命令行工具
//!
//! 本 crate 提供了与 procps-ng pwdx 兼容的进程工作目录查询功能。
//!
//! # 模块
//!
//! - [`cli`] - 命令行参数解析（使用 clap derive 宏）
//! - [`config`] - 运行时配置管理
//! - [`types`] - 核心类型定义
//! - [`error`] - 错误类型定义（使用 thiserror）
//! - [`formatter`] - 输出格式化功能
//! - [`runner`] - 主运行逻辑协调

pub mod cli;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod types;
