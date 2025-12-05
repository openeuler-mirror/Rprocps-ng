//! pmap - 报告进程的内存映射
//!
//! 本库提供了 pmap 命令的核心功能，用于显示进程的内存映射信息。

pub mod cli;
pub mod config;
pub mod formatter;
pub mod rc;
pub mod runner;
pub mod types;

// 重新导出常用类型
pub use cli::{print_help, print_version, ArgParser};
pub use config::{ConfigBuilder, ConfigExt};
pub use formatter::OutputFormatter;
pub use rc::RcManager;
pub use runner::PmapRunner;
pub use types::{AddressRange, Config, DisplayFormat, MemoryMapping, MappingTotals, RcOption};
