//! top - 实时进程监控工具
//!
//! 本 crate 提供了与 procps-ng top 兼容的实时进程监控功能。
//! 支持交互模式和批处理模式。
//!
//! # 模块
//!
//! - `cli` - 命令行参数解析
//! - `config` - 运行时配置管理
//! - `types` - 核心数据类型定义
//! - `error` - 错误类型定义
//! - `collector` - 系统和进程数据采集
//! - `formatter` - 输出格式化
//! - `ui` - TUI 渲染（交互模式）
//! - `input` - 键盘输入处理
//! - `runner` - 主运行逻辑协调

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod input;
pub mod runner;
pub mod types;
pub mod ui;

pub use cli::Cli;
pub use config::Config;
pub use error::TopError;
pub use runner::Runner;
pub use types::{MemoryScale, ProcessInfo, RunMode, SortKey, SystemSummary};
