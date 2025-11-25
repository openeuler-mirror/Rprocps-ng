//! libproc v2 - 新一代进程信息API
//!
//! 基于 libproc2 的设计理念，提供类型安全、高性能的进程信息访问接口。
//!
//! # 核心概念
//!
//! - **Item**: 类型安全的字段标识符
//! - **Process**: 轻量级进程句柄
//! - **ProcInfo**: 进程信息源和缓存管理
//! - **ProcessData**: 内部数据存储（延迟加载）
//! - **SysInfo**: 系统信息源（内存、CPU等）
//!
//! # 使用示例
//!
//! ## 进程信息
//!
//! ```rust,no_run
//! use libproc::v2::{ProcInfo, Pid, Comm, State};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let info = ProcInfo::new()?;
//!
//! // 获取单个进程
//! let process = info.get(1)?;
//! println!("PID: {}", process.get::<Pid>()?);
//! println!("Comm: {}", process.get::<Comm>()?);
//! println!("State: {}", process.get::<State>()?);
//!
//! // 迭代所有进程
//! for process in info.iter()? {
//!     if let Ok(comm) = process.get::<Comm>() {
//!         println!("{}: {}", process.pid(), comm);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 系统信息
//!
//! ```rust,no_run
//! use libproc::v2::SysInfo;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let sysinfo = SysInfo::new();
//! let meminfo = sysinfo.meminfo()?;
//! 
//! println!("Total Memory: {} KiB", meminfo.mem_total);
//! println!("Available: {} KiB", meminfo.mem_available);
//! # Ok(())
//! # }
//! ```

mod error;
mod item;
mod process;
mod process_data;
mod proc_info;
mod process_tree;
mod monitor;
mod cache;
mod sysinfo;

// 公开 items 模块
pub mod items;

// 公开进程树模块
pub mod tree {
    //! 进程树构建和遍历功能
    pub use super::process_tree::{ProcessNode, ProcessTree, TreeStats};
}

// 公开进程监控模块
pub use monitor::{
    ProcessEvent, ProcessSnapshot, ProcessMonitor, MonitorStats, MonitorBuilder,
};

// 公开缓存模块
pub use cache::{LruCache, CacheConfig, CacheStats};

// 公开系统信息模块
pub use sysinfo::{SysInfo, MemInfoData};

pub use error::{Error, Result};
pub use item::{Item, ItemId};
pub use process::Process;
pub use proc_info::ProcInfo;

// 导出常用的 Item 类型
pub use items::{
    // 基本信息
    Pid, Ppid, Comm, Cmdline, State, Session, TtyNr, Priority, Nice,
    // 用户和组
    Euid, Ruid, Suid, Fuid, Egid, Rgid, Sgid, Fgid,
    // 时间
    Utime, Stime, Cutime, Cstime, Starttime,
    // 内存
    VsizeBytes, RssBytes,
    // I/O 统计
    ReadBytes, WriteBytes, RChar, WChar, SyscR, SyscW, CancelledWriteBytes,
    // 网络信息
    TcpConnections, Tcp6Connections, UdpSockets, Udp6Sockets, UnixSockets,
    // 线程信息
    ThreadCount, ThreadIds, MainThreadId,
    // 文件系统相关
    Exe, Root,
};