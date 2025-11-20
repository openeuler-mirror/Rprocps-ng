//! 过滤器集合：从 CLI 派生 PID/PPID/Session/TTY/UID/GID 等过滤条件
//!
//! 职责：
//! - 承载并传递选择条件，供迭代与渲染阶段使用
//! - 维护 TTY 是否包含未知项的开关，与上游一致
//!
//! 兼容性：字段命名与含义对齐 procps-ng 的选择层。
use crate::cli;

#[derive(Clone, Debug)]
pub struct Filters {
    pub pid_filters: Vec<i32>,
    pub ppid_filters: Vec<i32>,
    pub sid_filters: Vec<i32>,
    pub tty_filters: Vec<String>,
    pub rgid_filters: Vec<u32>,
    pub egid_filters: Vec<u32>,
    pub euid_filters: Vec<u32>,
    pub ruid_filters: Vec<u32>,
    pub tty_want_unknown: bool,
}

pub fn build_filters(cli: &cli::Cli) -> Result<Filters, ()> {
    let mut pid_filters: Vec<i32> = Vec::new();
    if !cli.by_pid.is_empty() {
        pid_filters = cli.by_pid.clone();
        pid_filters.sort_unstable();
        pid_filters.dedup();
    }
    let mut ppid_filters: Vec<i32> = Vec::new();
    if !cli.by_ppid.is_empty() {
        ppid_filters = cli.by_ppid.clone();
        ppid_filters.sort_unstable();
        ppid_filters.dedup();
    }
    let mut sid_filters: Vec<i32> = Vec::new();
    if !cli.by_sid.is_empty() {
        sid_filters = cli.by_sid.clone();
        sid_filters.sort_unstable();
        sid_filters.dedup();
    }
    let mut tty_filters: Vec<String> = Vec::new();
    let mut tty_want_unknown = false;
    if !cli.by_tty.is_empty() {
        tty_filters = cli
            .by_tty
            .iter()
            .map(|t| {
                if let Some(rest) = t.strip_prefix("/dev/") {
                    rest.to_string()
                } else {
                    t.clone()
                }
            })
            .collect();
        tty_filters.sort_unstable();
        tty_filters.dedup();
        tty_want_unknown = tty_filters.iter().any(|s| s == "?");
    }
    let mut rgid_filters: Vec<u32> = Vec::new();
    if !cli.by_rgid.is_empty() {
        for f in &cli.by_rgid {
            if let Ok(n) = f.parse::<u32>() {
                rgid_filters.push(n);
            } else if let Some(n) = libproc::gid_by_name(f) {
                rgid_filters.push(n);
            } else {
                eprintln!("ps: No group named '{}'", f);
                return Err(());
            }
        }
        rgid_filters.sort_unstable();
        rgid_filters.dedup();
    }
    let mut egid_filters: Vec<u32> = Vec::new();
    if !cli.by_group.is_empty() {
        for f in &cli.by_group {
            if let Ok(n) = f.parse::<u32>() {
                egid_filters.push(n);
            } else if let Some(n) = libproc::gid_by_name(f) {
                egid_filters.push(n);
            } else {
                eprintln!("ps: Invalid process group: {}", f);
                eprintln!("ps: No group named '{}'", f);
                return Err(());
            }
        }
        egid_filters.sort_unstable();
        egid_filters.dedup();
    }
    let mut euid_filters: Vec<u32> = Vec::new();
    if !cli.by_euid.is_empty() {
        for f in &cli.by_euid {
            if let Ok(n) = f.parse::<u32>() {
                euid_filters.push(n);
            } else if let Some(n) = libproc::uid_by_name(f) {
                euid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return Err(());
            }
        }
        euid_filters.sort_unstable();
        euid_filters.dedup();
    }
    let mut ruid_filters: Vec<u32> = Vec::new();
    if !cli.by_ruid.is_empty() {
        for f in &cli.by_ruid {
            if let Ok(n) = f.parse::<u32>() {
                ruid_filters.push(n);
            } else if let Some(n) = libproc::uid_by_name(f) {
                ruid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return Err(());
            }
        }
        ruid_filters.sort_unstable();
        ruid_filters.dedup();
    }
    Ok(Filters {
        pid_filters,
        ppid_filters,
        sid_filters,
        tty_filters,
        rgid_filters,
        egid_filters,
        euid_filters,
        ruid_filters,
        tty_want_unknown,
    })
}
