//! # tload - 系统负载图形化显示工具
//!
//! `tload` 是一个用于实时显示系统负载平均值的命令行工具，以 ASCII 图形的形式
//! 展示系统负载的变化趋势。
//!
//! ## 功能特性
//!
//! - 实时显示系统 1 分钟、5 分钟、15 分钟负载平均值
//! - ASCII 字符图形化展示负载趋势
//! - 支持自定义更新间隔
//! - 支持手动和自动缩放
//! - 支持指定 TTY 设备输出
//! - 优雅的信号处理和资源清理
//!
//! ## 架构设计
//!
//! tload 采用模块化设计，主要包含以下模块：
//!
//! - [`types`] - 核心数据类型定义
//! - [`config`] - 配置管理和验证
//! - [`cli`] - 命令行参数解析
//! - [`collector`] - 系统负载数据采集
//! - [`timer`] - 更新间隔时间控制
//! - [`terminal`] - 终端控制和输出
//! - [`renderer`] - ASCII 图形渲染
//! - [`runner`] - 主运行循环协调器
//!
//! ## 使用示例
//!
//! ### 基本用法
//!
//! ```rust,no_run
//! use tload::{Config, TloadRunner};
//! use tload::cli::Cli;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // 解析命令行参数
//!     let cli = Cli::parse_args();
//!     
//!     // 创建配置
//!     let config = Config::from_cli(cli)?;
//!     
//!     // 创建并运行 tload
//!     let mut runner = TloadRunner::new(config)?;
//!     runner.run().await?;
//!     
//!     Ok(())
//! }
//! ```
//!
//! ### 自定义配置
//!
//! ```rust
//! use tload::Config;
//! use std::path::PathBuf;
//!
//! // 创建自定义配置
//! let config = Config {
//!     delay: 2,        // 2 秒更新一次
//!     scale: 10,       // 缩放为 10
//!     tty_path: None,  // 使用标准输出
//! };
//! ```
//!
//! ### 从命令行参数创建配置
//!
//! ```rust,no_run
//! use tload::{Config, cli::Cli};
//!
//! let cli = Cli::parse_args();
//! let config = Config::from_cli(cli)
//!     .expect("配置验证失败");
//! ```
//!
//! ## 命令行使用
//!
//! ```bash
//! # 使用默认配置（5 秒更新间隔，自动缩放）
//! tload
//!
//! # 指定更新间隔为 2 秒
//! tload -d 2
//!
//! # 指定手动缩放为 10
//! tload -s 10
//!
//! # 组合使用
//! tload -d 1 -s 5
//!
//! # 指定输出到特定 TTY
//! tload /dev/tty1
//!
//! # 显示帮助信息
//! tload --help
//!
//! # 显示版本信息
//! tload --version
//! ```
//!
//! ## 数据流
//!
//! ```text
//! CLI 参数解析
//!     ↓
//! 配置构建和验证
//!     ↓
//! 创建 TloadRunner
//!     ↓
//! 主运行循环:
//!   ┌─────────────────────────┐
//!   │ 1. 采集负载数据         │ ← LoadCollector
//!   │ 2. 更新渲染器           │ ← GraphRenderer
//!   │ 3. 渲染 ASCII 图形      │ ← GraphRenderer
//!   │ 4. 显示到终端           │ ← Terminal
//!   │ 5. 等待下一次更新       │ ← UpdateTimer
//!   └─────────────────────────┘
//!         ↓ (Ctrl+C)
//!   资源清理和退出
//! ```
//!
//! ## 错误处理
//!
//! 所有可能失败的操作都返回 `Result` 类型：
//!
//! ```rust,no_run
//! use tload::{Config, TloadRunner};
//! use tload::cli::Cli;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let cli = Cli::parse_args();
//!     let config = Config::from_cli(cli)?;
//!     let mut runner = TloadRunner::new(config)?;
//!     
//!     // 运行可能返回错误
//!     if let Err(e) = runner.run().await {
//!         eprintln!("tload 运行失败: {}", e);
//!         std::process::exit(1);
//!     }
//!     
//!     Ok(())
//! }
//! ```

// ============================================================================
// 模块声明
// ============================================================================

/// 命令行参数解析
///
/// 提供命令行参数的解析功能，支持所有 tload 选项。
pub mod cli;

/// 系统负载数据采集
///
/// 从 `/proc/loadavg` 读取系统负载平均值。
pub mod collector;

/// 配置管理
///
/// 提供配置的构建、验证和管理功能。
pub mod config;

/// ASCII 图形渲染
///
/// 将负载数据渲染为 ASCII 字符图形。
pub mod renderer;

// /// 主运行器
// ///
// /// 协调所有组件，实现主运行循环。
// pub mod runner;

/// 终端控制
///
/// 提供终端的初始化、输出和清理功能。
pub mod terminal;

// /// 时间控制
// ///
// /// 提供精确的更新间隔控制。
// pub mod timer;

/// 核心类型定义
///
/// 定义 tload 使用的所有核心数据类型。
pub mod types;

// ============================================================================
// 公共 API 重新导出
// ============================================================================

// 配置相关
pub use config::{Config, ConfigError};

// 运行器
// pub use runner::TloadRunner;

// 核心类型
pub use types::{GraphState, LoadData, LoadHistory, TloadError};

// 采集器
pub use collector::LoadCollector;

// 渲染器
pub use renderer::{GraphRenderer, RenderConfig};

// 终端
pub use terminal::Terminal;

// 定时器
// pub use timer::IntervalTimer;

// ============================================================================
// 库级常量
// ============================================================================

/// 默认更新间隔（秒）
pub const DEFAULT_DELAY_SECS: u64 = 5;

/// 最小更新间隔（秒）
pub const MIN_DELAY_SECS: u64 = 1;

/// 最大更新间隔（秒）
pub const MAX_DELAY_SECS: u64 = 3600;

/// 默认历史数据点数量
pub const DEFAULT_HISTORY_SIZE: usize = 100;

/// 最小缩放值
pub const MIN_SCALE: u32 = 1;

/// 最大缩放值
pub const MAX_SCALE: u32 = 1000;

// ============================================================================
// 版本信息
// ============================================================================

/// 获取 tload 版本号
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// 获取 tload 完整版本信息
pub fn version_info() -> String {
    format!(
        "{} version {} ({})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY")
    )
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        let ver = version();
        assert!(!ver.is_empty());
        assert!(ver.contains('.'));
    }

    #[test]
    fn test_version_info() {
        let info = version_info();
        assert!(info.contains("tload"));
        assert!(info.contains("version"));
    }

    #[test]
    fn test_config_from_cli() {
        use cli::Cli;
        let cli = Cli {
            delay: 5,
            scale: 1,
            tty: None,
            help: false,
            version: false,
        };
        let config = Config::from_cli(cli).expect("配置构建失败");
        assert_eq!(config.delay, 5);
        assert_eq!(config.scale, 1);
    }
}
