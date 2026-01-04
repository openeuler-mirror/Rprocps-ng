//! pmap - 报告进程的内存映射
//!
//! 本库提供了 pmap 命令的核心功能，用于显示进程的内存映射信息。
//!
//! # 功能特性
//!
//! - 显示进程的内存映射信息
//! - 支持多种输出格式（默认、扩展、详细、完整、设备）
//! - 支持地址范围过滤
//! - 支持配置文件（RC 文件）管理
//! - 支持静默模式和路径显示选项
//!
//! # 架构设计
//!
//! pmap 库采用模块化设计，主要包含以下模块：
//!
//! - [`cli`][]: 命令行参数解析
//! - [`config`][]: 配置管理和验证
//! - [`formatter`][]: 输出格式化
//! - [`rc`]: RC 配置文件处理
//! - [`runner`][]: 主运行器，协调各模块
//! - [`types`][]: 核心数据类型定义
//!
//! # 数据流
//!
//! ```text
//! 命令行参数 → ArgParser → Config → PmapRunner
//!                                         ↓
//!                                    libproc (读取 /proc)
//!                                         ↓
//!                                   MemoryMapping
//!                                         ↓
//!                                  OutputFormatter
//!                                         ↓
//!                                      输出
//! ```
//!
//! # 使用示例
//!
//! ## 基本使用
//!
//! ```no_run
//! use pmap::{Config, PmapRunner};
//!
//! # fn main() -> Result<(), String> {
//! // 创建配置
//! let mut config = Config::default();
//! config.pids = vec![1234];
//!
//! // 创建并运行 pmap
//! let runner = PmapRunner::new(config);
//! let exit_code = runner.run()?;
//!
//! println!("Exit code: {}", exit_code);
//! # Ok(())
//! # }
//! ```
//!
//! ## 使用命令行参数
//!
//! ```no_run
//! use pmap::{parse, PmapRunner, ConfigBuilder};
//! use pmap::types::{DisplayFormat, RcOption};
//!
//! # fn main() -> Result<(), String> {
//! // 解析命令行参数
//! let cli = parse();
//!
//! // 处理帮助和版本选项
//! if cli.help {
//!     pmap::print_help();
//!     return Ok(());
//! }
//! if cli.version {
//!     pmap::print_version();
//!     return Ok(());
//! }
//!
//! // 从 Cli 构建 Config
//! let mut builder = ConfigBuilder::new().pids(cli.pids);
//!
//! // 设置显示格式
//! if cli.everything {
//!     builder = builder.format(DisplayFormat::Everything);
//! } else if cli.detailed {
//!     builder = builder.format(DisplayFormat::Detailed);
//! } else if cli.extended {
//!     builder = builder.format(DisplayFormat::Extended);
//! } else if cli.device {
//!     builder = builder.format(DisplayFormat::Device);
//! }
//!
//! let config = builder.build().map_err(|e| e.to_string())?;
//!
//! // 运行 pmap
//! let runner = PmapRunner::new(config);
//! runner.run()?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 使用扩展格式
//!
//! ```no_run
//! use pmap::{Config, DisplayFormat, PmapRunner};
//!
//! # fn main() -> Result<(), String> {
//! let mut config = Config::default();
//! config.pids = vec![1234];
//! config.format = DisplayFormat::Extended;
//!
//! let runner = PmapRunner::new(config);
//! runner.run()?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 使用地址范围过滤
//!
//! ```no_run
//! use pmap::{AddressRange, Config, PmapRunner};
//!
//! # fn main() -> Result<(), String> {
//! let mut config = Config::default();
//! config.pids = vec![1234];
//! config.range = Some(AddressRange::new(0x400000, Some(0x500000)));
//!
//! let runner = PmapRunner::new(config);
//! runner.run()?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 使用配置构建器
//!
//! ```no_run
//! use pmap::{ConfigBuilder, DisplayFormat, PmapRunner};
//!
//! # fn main() -> Result<(), String> {
//! let config = ConfigBuilder::new()
//!     .pids(vec![1234, 5678])
//!     .format(DisplayFormat::Extended)
//!     .show_path(true)
//!     .quiet(false)
//!     .build()
//!     .map_err(|e| e.to_string())?;
//!
//! let runner = PmapRunner::new(config);
//! runner.run()?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 管理 RC 配置文件
//!
//! ```no_run
//! use pmap::{Config, RcManager, PmapResult};
//!
//! # fn main() -> PmapResult<()> {
//! // 创建默认 RC 文件
//! RcManager::create_default()?;
//!
//! // 读取 RC 文件
//! let config = RcManager::read_default()?;
//! println!("Format: {:?}", config.format);
//!
//! // 创建自定义 RC 文件
//! RcManager::create_to("/tmp/my.pmaprc")?;
//! # Ok(())
//! # }
//! ```
//!
//! ## 自定义输出格式化
//!
//! ```no_run
//! use pmap::{DisplayFormat, MemoryMapping, OutputFormatter};
//!
//! # fn main() {
//! let formatter = OutputFormatter::new(
//!     DisplayFormat::Extended,
//!     true,  // show_path
//!     false, // quiet
//! );
//!
//! let mappings: Vec<MemoryMapping> = vec![
//!     // ... 内存映射数据
//! ];
//!
//! let output = formatter.format(1234, &mappings);
//! print!("{}", output);
//! # }
//! ```
//!
//! # 与 libproc 的集成
//!
//! pmap 依赖 [`libproc`] 库来读取 `/proc` 文件系统中的进程信息：
//!
//! - 使用 [`libproc::maps::read_maps()`] 读取基本内存映射（`/proc/[pid]/maps`）
//! - 使用 [`libproc::maps::read_smaps()`] 读取详细内存信息（`/proc/[pid]/smaps`）
//!
//! 根据显示格式的不同，pmap 会选择合适的数据源：
//!
//! - **Default** 和 **Device** 格式：使用 `read_maps()`
//! - **Extended**、**Detailed** 和 **Everything** 格式：使用 `read_smaps()`
//!
//! # 错误处理
//!
//! 库中的大多数函数返回 `Result<T, String>`，其中错误信息以字符串形式提供。
//! 主要的错误类型包括：
//!
//! - 配置验证错误（无效的 PID、地址范围等）
//! - 文件 I/O 错误（无法读取 `/proc` 文件、RC 文件等）
//! - 解析错误（无效的命令行参数、RC 文件格式等）
//!
//! # 性能考虑
//!
//! - 对于大型进程，读取 smaps 可能比较慢，因为它包含详细的内存统计信息
//! - 如果只需要基本信息，使用默认格式会更快
//! - 处理多个 PID 时，错误会被记录但不会中断处理流程
//!
//! # 兼容性
//!
//! pmap 设计为与 procps-ng 的 pmap 命令兼容，支持相同的命令行选项和输出格式。
//!
//! [`libproc`]: ../libproc/index.html
//! [`libproc::maps::read_maps()`]: ../libproc/maps/fn.read_maps.html
//! [`libproc::maps::read_smaps()`]: ../libproc/maps/fn.read_smaps.html

// 模块声明
pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod rc;
pub mod runner;
pub mod types;

// 重新导出核心类型和函数
//
// 这些是库的公共 API，用户可以直接使用这些类型和函数
// 而无需深入了解内部模块结构。

/// 命令行参数结构体
pub use cli::Cli;

/// 命令行参数解析器（兼容层）
pub use cli::ArgParser;

/// 解析命令行参数
pub use cli::parse;

/// 从迭代器解析命令行参数
pub use cli::parse_from;

/// 尝试从迭代器解析命令行参数
pub use cli::try_parse_from;

/// 打印帮助信息
pub use cli::print_help;

/// 打印版本信息
pub use cli::print_version;

/// 配置构建器，用于以流畅的方式构建配置
pub use config::ConfigBuilder;

/// 配置扩展 trait，提供额外的配置方法
pub use config::ConfigExt;

/// 输出格式化器，负责将内存映射数据格式化为字符串
pub use formatter::OutputFormatter;

/// RC 配置文件管理器
pub use rc::RcManager;

/// pmap 主运行器，协调所有组件完成任务
pub use runner::PmapRunner;

/// 地址范围，用于过滤内存映射
pub use types::AddressRange;

/// pmap 配置
pub use types::Config;

/// 显示格式枚举
pub use types::DisplayFormat;

/// 内存映射信息
pub use types::MemoryMapping;

/// 内存映射统计总计
pub use types::MappingTotals;

/// RC 文件操作选项
pub use types::RcOption;

/// pmap 错误类型
pub use error::PmapError;

/// pmap Result 类型别名
pub use error::Result as PmapResult;

/// 内存映射数据采集器
pub use collector::Collector;
