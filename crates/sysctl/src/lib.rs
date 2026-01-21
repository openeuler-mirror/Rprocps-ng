//! # sysctl 库
//!
//! 提供 sysctl 命令的核心功能实现，用于查看和修改 Linux 内核参数。
//!
//! ## 模块概述
//!
//! - [`cli`] - 命令行参数解析，使用 clap 定义所有命令行选项
//! - [`config`] - 运行时配置结构，包含操作类型、输出模式等选项
//! - [`types`] - 核心类型定义，包括 `Operation`、`OutputMode`、`SysctlParam`
//! - [`error`] - 错误类型定义，提供与上游 procps-ng 一致的错误消息格式
//! - [`collector`] - 数据采集器，负责从 /proc/sys 读取和写入内核参数
//! - [`formatter`] - 输出格式化器，支持标准、仅名称、仅值和二进制输出模式
//! - [`runner`] - 运行器，协调各模块执行主逻辑
//!
//! ## 快速开始
//!
//! ```rust,no_run
//! use sysctl::cli;
//! use sysctl::runner::Runner;
//!
//! // 解析命令行参数并获取配置
//! let config = cli::parse().expect("Failed to parse arguments");
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```
//!
//! ## 读取内核参数
//!
//! ```rust,no_run
//! use sysctl::collector::SysctlCollector;
//!
//! let collector = SysctlCollector::new();
//!
//! // 读取单个参数
//! match collector.read_param("kernel.hostname") {
//!     Ok(param) => println!("{} = {}", param.name, param.value),
//!     Err(e) => eprintln!("Error: {}", e),
//! }
//! ```
//!
//! ## 格式化输出
//!
//! ```rust
//! use sysctl::formatter::SysctlFormatter;
//! use sysctl::types::{OutputMode, SysctlParam};
//!
//! let formatter = SysctlFormatter::new(OutputMode::Standard);
//! let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
//!
//! // 输出: "kernel.hostname = myhost"
//! println!("{}", formatter.format_param(&param));
//! ```

/// 命令行参数解析模块
///
/// 使用 clap 定义 sysctl 命令的所有命令行选项，包括：
/// - `-a/--all`: 显示所有内核参数
/// - `-n/--values`: 仅显示参数值
/// - `-N/--names`: 仅显示参数名
/// - `-w/--write`: 写入参数值
/// - `-p/--load`: 从文件加载配置
/// - `--system`: 从系统目录加载配置
/// - 等等
pub mod cli;

/// 数据采集模块
///
/// 提供 `SysctlCollector` 结构，负责：
/// - 从 /proc/sys 读取内核参数
/// - 向 /proc/sys 写入内核参数
/// - 列出所有可读的内核参数
/// - 从配置文件加载参数
/// - 从系统目录加载配置
pub mod collector;

/// 运行时配置模块
///
/// 提供 `Config` 结构，包含：
/// - `operation`: 操作类型（显示所有、读取、写入、加载文件、加载系统）
/// - `output_mode`: 输出模式（标准、仅名称、仅值、二进制）
/// - `ignore_errors`: 是否忽略错误
/// - `quiet`: 是否静默模式
/// - `dry_run`: 是否模拟运行
pub mod config;

/// 错误处理模块
///
/// 提供 `SysctlError` 枚举和 `Result` 类型别名：
/// - `Io`: I/O 错误
/// - `Parse`: 解析错误
/// - `PermissionDenied`: 权限拒绝
/// - `NotFound`: 参数不存在
/// - `ReadOnly`: 参数只读
/// - `InvalidValue`: 无效的参数值
///
/// 错误消息格式与上游 procps-ng sysctl 保持一致。
pub mod error;

/// 输出格式化模块
///
/// 提供 `SysctlFormatter` 结构，支持多种输出格式：
/// - `Standard`: "name = value" 格式
/// - `NamesOnly`: 仅输出参数名
/// - `ValuesOnly`: 仅输出参数值
/// - `Binary`: 输出值时不添加换行符
pub mod formatter;

/// 运行器模块
///
/// 提供 `Runner` 结构，协调各模块执行主逻辑：
/// - 根据配置执行相应的操作
/// - 使用 collector 采集数据
/// - 使用 formatter 格式化输出
/// - 返回与上游一致的退出码
pub mod runner;

/// 核心类型定义模块
///
/// 定义 sysctl 命令使用的核心类型：
/// - `Operation`: 操作类型枚举
/// - `OutputMode`: 输出模式枚举
/// - `SysctlParam`: 内核参数结构，包含名称、值和路径
pub mod types;

// 重新导出常用类型，方便外部使用
pub use cli::Cli;
pub use collector::SysctlCollector;
pub use config::Config;
pub use error::{Result, SysctlError};
pub use formatter::SysctlFormatter;
pub use runner::Runner;
pub use types::{Operation, OutputMode, SysctlParam};
