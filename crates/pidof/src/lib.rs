//! pidof - 查找正在运行的程序的进程 ID
//!
//! 本 crate 提供了 pidof 命令的核心功能实现，用于根据程序名查找匹配的进程 ID。
//! 完全对齐 procps-ng 4.0.5 的 pidof 行为。
//!
//! # 模块结构
//!
//! - [`cli`] - 命令行参数解析
//! - [`types`] - 核心类型定义
//! - [`error`] - 错误处理
//! - [`filter`] - 进程过滤逻辑
//! - [`finder`] - 进程查找核心逻辑
//! - [`matcher`] - 进程名匹配逻辑
//! - [`output`] - 输出格式化
//!
//! # 示例
//!
//! ```no_run
//! use libproc::ProcInfo;
//! use pidof::{cli, finder};
//!
//! // 解析命令行参数
//! let cli_args = cli::parse();
//!
//! // 转换为 Config
//! let config = cli_args.to_config();
//!
//! // 创建 ProcInfo 实例
//! let info = ProcInfo::new();
//!
//! // 执行查找
//! let exit_code = finder::run(&info, &config);
//! ```

pub mod cli;
pub mod error;
pub mod filter;
pub mod finder;
pub mod matcher;
pub mod output;
pub mod types;

// 重新导出常用类型
pub use error::{PidofError, Result};
pub use types::Config;
pub use types::MatchResult;
