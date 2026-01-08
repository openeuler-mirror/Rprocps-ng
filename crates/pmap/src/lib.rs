//! pmap - 报告进程的内存映射
//!
//! 本 crate 提供了与 procps-ng pmap 兼容的进程内存映射显示功能。
//! 支持多种输出格式和配置选项。
//!
//! # 模块
//!
//! - `cli` - 命令行参数解析
//! - `config` - 运行时配置管理
//! - `types` - 核心数据类型定义
//! - `error` - 错误类型定义
//! - `collector` - 内存映射数据采集
//! - `formatter` - 输出格式化
//! - `runner` - 主运行逻辑协调
//! - `rc` - RC 配置文件管理
//!
//! # 数据流
//!
//! ```text
//! 命令行参数 → Cli → Config → PmapRunner
//!                                   ↓
//!                              Collector (读取 /proc)
//!                                   ↓
//!                             MemoryMapping
//!                                   ↓
//!                            OutputFormatter
//!                                   ↓
//!                                 输出
//! ```
//!
//! # 示例
//!
//! ## 基本使用
//!
//! ```rust,no_run
//! use pmap::{parse, print_help, print_version, Config, PmapRunner};
//!
//! let cli = parse();
//! if cli.help {
//!     print_help();
//!     return;
//! }
//! if cli.version {
//!     print_version();
//!     return;
//! }
//! let config = Config::from_cli(&cli).expect("配置解析失败");
//! let runner = PmapRunner::new(config);
//! let exit_code = runner.run().expect("运行失败");
//! std::process::exit(exit_code);
//! ```

//! ## 使用配置构建器
//!
//! ```rust,no_run
//! use pmap::{ConfigBuilder, DisplayFormat, PmapRunner};
//!
//! let config = ConfigBuilder::new()
//!     .pids(vec![1234, 5678])
//!     .format(DisplayFormat::Extended)
//!     .show_path(true)
//!     .build()
//!     .expect("配置构建失败");
//!
//! let runner = PmapRunner::new(config);
//! runner.run().expect("运行失败");
//! ```
//!
//! ## 管理 RC 配置文件
//!
//! ```rust,no_run
//! use pmap::{RcManager, PmapResult, RcConfig};
//!
//! // 创建默认 RC 文件
//! RcManager::create_default().expect("创建失败");
//!
//! // 读取 RC 文件
//! let rc_config: RcConfig = RcManager::read_default().expect("读取失败");
//! println!("Enabled fields: {:?}", rc_config.enabled_fields);
//! println!("Show path: {}", rc_config.show_path);
//! ```
//!
//! # 与 libproc 的集成
//!
//! pmap 依赖 `libproc` 库来读取 `/proc` 文件系统中的进程信息：
//!
//! - 使用 `libproc::maps::read_maps()` 读取基本内存映射
//! - 使用 `libproc::maps::read_smaps()` 读取详细内存信息
//!
//! 根据显示格式的不同，pmap 会选择合适的数据源：
//!
//! - **Default** 和 **Device** 格式：使用 `read_maps()`
//! - **Extended**、**Detailed** 和 **Everything** 格式：使用 `read_smaps()`

// 公开模块
pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod rc;
pub mod runner;
pub mod types;

// 重新导出 CLI 相关
pub use cli::{
    parse, parse_from, print_help, print_help_no_leading_newline, print_help_to_stderr,
    print_version, try_parse, try_parse_from, ArgParser, Cli,
};

// 重新导出配置相关
pub use config::{ConfigBuilder, ConfigExt};
pub use types::{AddressRange, Config, DisplayFormat, RcConfig, RcField, RcOption};

// 重新导出错误类型
pub use error::{PmapError, Result as PmapResult};

// 重新导出核心类型
pub use types::{MappingTotals, MemoryMapping};

// 重新导出功能模块
pub use collector::Collector;
pub use formatter::OutputFormatter;
pub use rc::RcManager;
pub use runner::PmapRunner;
