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
//!
//! # 示例
//!
//! ```no_run
//! use top::{cli, Config, Runner};
//!
//! let cli = cli::parse();
//! let config = Config::from_cli(&cli).expect("配置解析失败");
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod input;
pub mod runner;
pub mod types;
pub mod ui;

// 重新导出主要类型，方便外部使用
pub use cli::Cli;
pub use collector::SystemCollector;
pub use config::Config;
pub use error::TopError;
pub use formatter::TopFormatter;
pub use input::{InputAction, InputHandler};
pub use runner::Runner;
pub use types::{
    CpuStats, MemoryScale, MemoryStats, ProcessInfo, RunMode, SortKey, SwapStats, SystemSummary,
    TaskStats,
};
pub use ui::TopUI;
