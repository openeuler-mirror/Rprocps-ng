//! w 命令库
//!
//! 本库提供了显示当前登录用户及其活动的功能，实现了 procps-ng w 命令的核心功能。
//!
//! # 模块
//!
//! - [`types`] - 核心类型定义（OutputFormat, UserSession, SystemInfo）
//! - [`error`] - 错误类型定义
//! - [`config`] - 运行时配置
//! - [`cli`] - 命令行参数解析
//! - [`collector`] - 数据采集（utmp、进程信息、系统信息）
//! - [`formatter`] - 输出格式化
//! - [`runner`] - 程序运行器
//!
//! # 示例
//!
//! ```no_run
//! use w::cli;
//! use w::runner::Runner;
//!
//! // 解析命令行参数并获取配置
//! let config = cli::parse().expect("Failed to parse arguments");
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

/// 命令行参数解析模块
///
/// 使用 pico-args 定义 w 命令的所有命令行选项，包括：
/// - `-h/--no-header`: 省略标题行
/// - `-s/--short`: 短格式输出
/// - `-f/--from`: 切换 FROM 字段显示
/// - `-V/--version`: 显示版本信息
/// - `user`: 可选的用户名过滤参数
pub mod cli;

/// 数据采集模块
///
/// 提供 `SessionCollector` 结构，负责：
/// - 读取 utmp 获取登录用户信息
/// - 从 /proc/uptime 和 /proc/loadavg 获取系统信息
/// - 计算用户空闲时间、JCPU、PCPU
/// - 获取用户当前进程信息
pub mod collector;

/// 运行时配置模块
///
/// 提供 `Config` 结构，包含：
/// - `format`: 输出格式（标准或短格式）
/// - `show_header`: 是否显示标题
/// - `show_from`: 是否显示 FROM 字段
/// - `user_filter`: 用户名过滤
pub mod config;

/// 错误处理模块
///
/// 提供 `WError` 枚举：
/// - `Io`: I/O 错误
/// - `Parse`: 解析错误
/// - `Utmp`: utmp 读取错误
///
/// 错误消息格式与上游 procps-ng w 保持一致。
pub mod error;

/// 输出格式化模块
///
/// 提供 `WFormatter` 结构，支持：
/// - 标准格式输出（包含所有列）
/// - 短格式输出（省略 LOGIN@、JCPU、PCPU 列）
/// - 系统信息标题行格式化
/// - 时间和空闲时间格式化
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
/// 定义 w 命令使用的核心类型：
/// - `OutputFormat`: 输出格式枚举（Standard, Short）
/// - `UserSession`: 用户会话信息结构
/// - `SystemInfo`: 系统信息结构
pub mod types;
