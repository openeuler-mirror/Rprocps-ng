pub mod compat;
pub mod errors;
pub mod procfs;
pub mod sysinfo;

pub use compat::{
    container_env_enabled, ensure_compat, format_cputime_ticks, gid_by_name, hz, pagesize,
    sched_class_code, screen_cols, uid_by_name, uptime_secs,
};

pub use errors::{Error, Result};

pub use procfs::*;
pub use sysinfo::*;

pub fn init() {
    compat::ensure_compat();
}
