//! compat 模块：平台/环境兼容层与格式化辅助
//!
//! 能力概览：
//! - 环境探测：`ensure_compat()` 初始化运行环境（如 HZ、页大小、终端列数）
//! - ID 解析：`uid_by_name()`、`gid_by_name()`
//! - 调度类编码：`sched_class_code()`
//! - 终端能力：`screen_cols()`
//! - 时间/格式化：`uptime_secs()`、`format_cputime_ticks()`
//!
//! 约束：
//! - 不污染标准输出；仅作为工具实现的底层能力
//! - 优先走标准库与轻量 `libc` 绑定，避免复杂依赖
//!
mod env;
mod ids;
mod init;
mod sched;
mod sys;
mod term;
mod time;

pub use env::container_env_enabled;
pub use ids::{gid_by_name, uid_by_name};
pub use init::ensure_compat;
pub use sched::sched_class_code;
pub use sys::{hz, pagesize};
pub use term::{screen_cols, stdout_is_tty};
pub use time::{format_cputime_ticks, uptime_secs};
