//! procfs 模块：封装对 `/proc` 文件系统的访问与解析
//!
//! 子模块概览：
//! - `pids`：进程/线程枚举与字段采集（`stat`、`status`、`cmdline` 等）
//! - `meminfo`：系统内存信息解析
//! - `stat`：系统级统计（如 `btime`）
//!
//! 设计约束：
//! - 读取/解析分层：`read_*_raw` 仅负责 I/O；`parse_*` 为纯函数解析
//! - 兼容性优先：字段与路径严格对齐原生 procps-ng
//! - API 稳定：优先新增便捷函数，避免破坏既有签名
//!
pub mod meminfo;
pub mod pids;
pub mod stat;

pub use meminfo::{parse_meminfo_str, read_meminfo, MemInfo};
pub use pids::list_task_tids;
pub use pids::{
    list_pids, parse_statm_str, pids_get, pids_new, pids_new_from_list, processes,
    read_cmdline_for, read_comm_for, read_proc_cmdline, read_proc_cmdline_bytes, read_proc_comm,
    read_proc_environ, read_proc_environ_bytes, read_proc_stat, read_proc_stat_raw,
    read_proc_statm, read_proc_statm_info, read_proc_status, read_proc_tty_name, read_proc_wchan,
    read_stat_for, read_status_for, read_task_comm, read_task_stat, read_task_stat_raw,
    thread_stack_for, threads_get, threads_new, FetchType, PidItem, PidsInfo, PidsStack, Process,
    StatmInfo, TaskId, ThreadsInfo,
};
pub use stat::{parse_btime_reader, read_btime};
