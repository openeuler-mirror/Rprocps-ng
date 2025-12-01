//! watch 命令库
//!
//! 本库实现了 watch 命令的核心功能，用于周期性执行命令并显示输出。
//!
//! # 模块结构
//!
//! - [`types`] - 核心类型定义
//! - [`cli`] - 命令行参数解析
//! - [`config`] - 配置管理
//! - [`executor`] - 命令执行器
//! - [`display`] - 终端显示管理
//! - [`differ`] - 输出差异检测
//! - [`terminal`] - 终端控制
//! - [`timer`] - 时间间隔控制
//! - [`runner`] - 主运行循环

pub mod cli;
pub mod config;
pub mod differ;
pub mod display;
pub mod executor;
pub mod runner;
pub mod terminal;
pub mod timer;
pub mod types;
