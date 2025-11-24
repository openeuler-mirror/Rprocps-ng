//! Rprocps-ng 核心库：libproc
//!
//! 该 crate 为 Rprocps-ng 各子工具（如 `free-rs`、`uptime-rs`、`ps-rs`、`top-rs` 等）
//! 提供与原生 procps-ng 一致的底层能力，包括 `/proc` 解析、系统信息汇总、
//! 以及与 C 版实现一致的格式化/兼容性处理。
//!
//! 设计原则
//! - 兼容性优先：所有输出严格对齐原生 procps-ng
//! - 忠实重构：遵循原 C 代码的数据结构与算法逻辑
//! - 模块组织保持一致：以功能域拆分为 `compat`、`errors`、`procfs`、`sysinfo`
//!
//! 模块概览
//! - `compat`：平台/环境兼容性探测与格式化辅助（如 `hz()`、`pagesize()`、`screen_cols()`、`sched_class_code()` 等）
//! - `errors`：统一错误类型与 `Result` 封装
//! - `procfs`：对 `/proc` 文件系统的解析（如 `stat`、`meminfo`、`pids`）
//! - `sysinfo`：系统信息汇总（如 `uptime`、`memory`、`users`）
//!
//! 使用方式（示例）
//! ```rust,no_run
//! // 在各二进制工具入口尽早调用，以完成兼容性探测/预热
//! libproc::init();
//!
//! // 统一任务标识的读取
//! use libproc::procfs::{TaskId, read_stat_for};
//! let task = TaskId::Proc(1);
//! let _stat = read_stat_for(&task).unwrap();
//! ```
pub mod compat;
pub mod errors;
pub mod procfs;
pub mod sysinfo;

// v2 API - 新一代进程信息接口
pub mod v2;

pub use compat::{
    container_env_enabled, ensure_compat, format_cputime_ticks, gid_by_name, hz, pagesize,
    sched_class_code, screen_cols, stdout_is_tty, uid_by_name, uptime_secs,
};

pub use errors::{Error, Result};

pub use procfs::*;
pub use sysinfo::*;

/// 初始化 libproc 的运行环境并执行兼容性探测。
/// 应在各子工具的入口尽早调用，以确保行为与原生 procps-ng 保持一致。
pub fn init() {
    compat::ensure_compat();
}
