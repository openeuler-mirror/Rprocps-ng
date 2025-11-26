//! PS 命令的 Rust 实现
//!
//! 本库提供了 ps 命令的核心功能，采用分层架构设计：
//! - CLI 层：命令行参数解析和验证
//! - Config 层：配置构建和管理
//! - Domain 层：核心业务逻辑和模型
//! - Collector 层：进程数据采集
//! - Renderer 层：输出渲染
//! - App 层：应用流程编排

pub mod app;
pub mod cli;
pub mod collector;
pub mod config;
pub mod domain;
pub mod renderer;

// 重新导出常用类型
pub use app::{PsApp, PsError};
pub use config::PsConfig;
pub use domain::Process;
