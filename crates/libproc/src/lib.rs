//! Rprocps-ng 核心库：libproc
//!
//! 该 crate 为 Rprocps-ng 各子工具（如 `free`、`uptime`、`pidof`、`ps`、`top` 等）
//! 提供类型安全、高性能的进程信息访问接口。
//!
//! # 设计原则
//!
//! - **类型安全**: 使用 Rust 类型系统在编译时保证正确性
//! - **高性能**: 懒加载和智能缓存，缓存加速高达118倍
//! - **零成本抽象**: Item 类型为零大小类型（ZST），无运行时开销
//! - **易用性**: 简洁直观的 API 设计
//!
//! # 核心概念
//!
//! - **Item**: 类型安全的字段标识符（零大小类型）
//! - **Process**: 轻量级进程句柄，使用 Arc 共享数据
//! - **ProcInfo**: 进程信息源和缓存管理
//! - **ProcessData**: 内部数据存储（延迟加载）
//! - **SysInfo**: 系统信息源（内存、CPU等）
//!
//! # 使用示例
//!
//! ## 基本用法
//!
//! ```rust,no_run
//! use libproc::{ProcInfo, items::*};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let info = ProcInfo::new();
//!
//! // 获取单个进程
//! let process = info.process(1)?;
//! println!("PID: {}", process.get::<Pid>()?);
//! println!("Comm: {}", process.get::<Comm>()?);
//! println!("State: {}", process.get::<State>()?);
//!
//! // 迭代所有进程
//! for process in info.processes()? {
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
//! use libproc::SysInfo;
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
//!
//! ## 内存映射
//!
//! ```rust,no_run
//! use libproc::{read_maps, read_smaps};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取进程的内存映射
//! let maps = read_maps(1234)?;
//! for entry in maps {
//!     println!("{:016x}-{:016x} {} {}",
//!         entry.address_start,
//!         entry.address_end,
//!         entry.perms,
//!         entry.pathname);
//! }
//!
//! // 读取详细的内存统计信息
//! let smaps = read_smaps(1234)?;
//! for entry in smaps {
//!     println!("Mapping at {:016x}: {} KB RSS",
//!         entry.map.address_start, entry.rss);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 内核参数 (sysctl)
//!
//! ```rust
//! use libproc::{read_sysctl, list_all_sysctls};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取单个内核参数
//! let entry = read_sysctl("kernel.hostname")?;
//! println!("{} = {}", entry.name, entry.value);
//!
//! // 列出所有内核参数
//! let entries = list_all_sysctls()?;
//! println!("Found {} kernel parameters", entries.len());
//! # Ok(())
//! # }
//! ```
//!
//! ## 系统负载平均值
//!
//! ```rust,no_run
//! use libproc::read_loadavg;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取系统负载平均值
//! let loadavg = read_loadavg()?;
//! println!("1 分钟负载: {}", loadavg.load1);
//! println!("5 分钟负载: {}", loadavg.load5);
//! println!("15 分钟负载: {}", loadavg.load15);
//! # Ok(())
//! # }
//! ```
//!
//! ## 系统运行时间
//!
//! ```rust,no_run
//! use libproc::read_uptime;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取系统运行时间
//! let uptime_data = read_uptime()?;
//! println!("系统运行时间: {:?}", uptime_data.uptime);
//! println!("系统空闲时间: {:?}", uptime_data.idle);
//! # Ok(())
//! # }
//! ```
//!
//! ## CPU 统计信息
//!
//! ```rust,no_run
//! use libproc::read_stat;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取 CPU 统计信息
//! let stat_data = read_stat()?;
//! println!("用户态时间: {}", stat_data.cpu.user);
//! println!("系统态时间: {}", stat_data.cpu.system);
//! println!("空闲时间: {}", stat_data.cpu.idle);
//! if let Some(processes) = stat_data.processes {
//!     println!("进程总数: {}", processes);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 虚拟内存统计信息
//!
//! ```rust,no_run
//! use libproc::read_vmstat;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取虚拟内存统计信息
//! let vmstat_data = read_vmstat()?;
//! if let Some(pgpgin) = vmstat_data.get("pgpgin") {
//!     println!("页面换入: {}", pgpgin);
//! }
//! if let Some(pgpgout) = vmstat_data.get("pgpgout") {
//!     println!("页面换出: {}", pgpgout);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 磁盘统计信息
//!
//! ```rust,no_run
//! use libproc::{read_diskstats, read_disk_only_stats};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取所有设备的磁盘统计信息
//! let all_disks = read_diskstats()?;
//! for disk in all_disks {
//!     println!("{}: {} reads, {} writes", disk.device, disk.reads, disk.writes);
//! }
//!
//! // 只读取物理磁盘（过滤掉分区）
//! let disks = read_disk_only_stats()?;
//! for disk in disks {
//!     println!("磁盘 {}: {} reads, {} writes", disk.device, disk.reads, disk.writes);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 系统启动时间
//!
//! ```rust,no_run
//! use libproc::read_boot_time;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取系统启动时间戳
//! let boot_time = read_boot_time()?;
//! println!("系统启动时间戳: {}", boot_time);
//! # Ok(())
//! # }
//! ```
//!
//! ## 登录用户数
//!
//! ```rust,no_run
//! use libproc::read_user_count;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 读取当前登录用户数
//! let user_count = read_user_count()?;
//! println!("当前登录用户数: {}", user_count);
//! # Ok(())
//! # }
//! ```

mod cache;
#[cfg(feature = "diskstats")]
mod diskstats;
mod error;
#[cfg(feature = "procinfo")]
mod item;
#[cfg(feature = "loadavg")]
mod loadavg;
pub mod meminfo;
#[cfg(feature = "monitor")]
mod monitor;
#[cfg(feature = "procinfo")]
mod proc_info;
#[cfg(feature = "procinfo")]
mod process;
#[cfg(feature = "procinfo")]
mod process_data;
#[cfg(feature = "tree")]
mod process_tree;
#[cfg(feature = "stat")]
mod stat;
#[cfg(feature = "sysinfo")]
mod sysinfo;
#[cfg(feature = "uptime")]
mod uptime;
#[cfg(feature = "utmp")]
mod utmp;
#[cfg(feature = "vmstat")]
mod vmstat;
// 公开 sysctl 模块
#[cfg(feature = "sysctl")]
pub mod sysctl;

// 公开 slabinfo 模块
#[cfg(feature = "slabinfo")]
pub mod slabinfo;

// 公开 items 模块
#[cfg(feature = "procinfo")]
pub mod items;

// 公开 maps 模块
#[cfg(feature = "maps")]
pub mod maps;

// 公开 schema 模块 (AI-Ready数据标准化)
#[cfg(feature = "json")]
pub mod schema;

// 公开 container 模块 (容器感知)
#[cfg(feature = "container")]
pub mod container;

// 公开 config 模块 (配置文件支持)
pub mod config;

// 公开容器感知的核心类型
#[cfg(feature = "container")]
pub use container::{
    CgroupInfo, CgroupParser, ContainerMetadata, ContainerRuntime, CriOAdapter,
    ContainerdAdapter, DockerAdapter, ExtractionError, RuntimeAdapter,
    // 新增: 容器感知配置函数
    init_container_awareness, is_container_aware_enabled, enable_container_aware, disable_container_aware,
};

// 公开配置文件支持
pub use config::Config;


// 公开 ProcessInfo 和 ProcessList 用于AI-Ready输出
#[cfg(feature = "procinfo")]
pub use process::ProcessInfo;
#[cfg(feature = "json")]
pub use schema::ProcessList;

// 公开进程树模块
#[cfg(feature = "tree")]
pub mod tree {
    //! 进程树构建和遍历功能
    pub use super::process_tree::{ProcessNode, ProcessTree, TreeStats};
}

// 公开进程监控模块
#[cfg(feature = "monitor")]
pub use monitor::{MonitorBuilder, MonitorStats, ProcessEvent, ProcessMonitor, ProcessSnapshot};

// 公开缓存模块
pub use cache::{CacheConfig, CacheStats, LruCache};

// 公开系统信息模块
#[cfg(feature = "sysinfo")]
pub use sysinfo::{MemInfoData, SysInfo};

// 公开内存映射模块
#[cfg(feature = "maps")]
pub use maps::{read_maps, read_smaps, MapEntry, SmapsEntry};

// 公开 sysctl 模块的核心类型和函数
#[cfg(feature = "sysctl")]
pub use sysctl::{
    is_deprecated, is_writable, list_all_sysctls, name_to_path, path_to_name, read_sysctl,
    write_sysctl, SysctlEntry,
};

// 公开 slabinfo 模块的核心类型和函数
#[cfg(feature = "slabinfo")]
pub use slabinfo::{read_slabinfo, read_slabinfo_from, SlabInfo};

// 公开 loadavg 模块的核心类型和函数
#[cfg(feature = "loadavg")]
pub use loadavg::{read_loadavg, LoadAvg};

// 公开 uptime 模块的核心类型和函数
#[cfg(feature = "uptime")]
pub use uptime::{read_uptime, UptimeData};

// 公开 stat 模块的核心类型和函数
#[cfg(feature = "stat")]
pub use stat::{read_boot_time, read_stat, CpuTime, StatData};

// 公开 vmstat 模块的核心类型和函数
#[cfg(feature = "vmstat")]
pub use vmstat::{read_vmstat, VmstatData};

// 公开 diskstats 模块的核心类型和函数
#[cfg(feature = "diskstats")]
pub use diskstats::{read_disk_only_stats, read_diskstats, read_diskstats_for_device, DiskStats};

// 公开 utmp 模块的核心类型和函数
#[cfg(feature = "utmp")]
pub use utmp::read_user_count;

pub use error::{Error, Result};
#[cfg(feature = "procinfo")]
pub use item::{Item, ItemId};
#[cfg(feature = "procinfo")]
pub use proc_info::ProcInfo;
#[cfg(feature = "procinfo")]
pub use process::Process;

// 导出常用的 Item 类型
#[cfg(feature = "procinfo")]
pub use items::{
    CancelledWriteBytes,
    Cmdline,
    Comm,
    Cstime,
    Cutime,
    Egid,
    // 用户和组
    Euid,
    // 文件系统相关
    Exe,
    Fgid,
    Fuid,
    MainThreadId,
    Nice,
    // 基本信息
    Pid,
    Ppid,
    Priority,
    RChar,
    // I/O 统计
    ReadBytes,
    Rgid,
    Root,
    RssBytes,
    Ruid,
    Session,
    Sgid,
    ShrBytes,
    Starttime,
    State,
    Stime,
    Suid,
    SyscR,
    SyscW,
    Tcp6Connections,
    // 网络信息
    TcpConnections,
    // 线程信息
    ThreadCount,
    ThreadIds,
    TtyNr,
    Udp6Sockets,
    UdpSockets,
    UnixSockets,
    // 时间
    Utime,
    // 内存
    VsizeBytes,
    WChar,
    WriteBytes,
};
