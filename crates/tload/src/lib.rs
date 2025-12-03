//! tload 命令库
//!
//! 本库实现了 tload 命令的核心功能，用于图形化显示系统负载平均值。

pub mod cli;
pub mod collector;
pub mod config;
pub mod renderer;
pub mod runner;
pub mod terminal;
pub mod timer;
pub mod types;