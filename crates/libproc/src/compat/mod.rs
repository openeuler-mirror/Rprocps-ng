pub fn ensure_compat() {}

pub fn container_env_enabled() -> bool {
    std::env::var_os("PROCPS_CONTAINER").is_some()
}

static HZ: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

pub fn hz() -> f64 {
    *HZ.get_or_init(|| {
        let mut v = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
        if v <= 0.0 {
            v = 100.0;
        }
        if v < 10.0 {
            v = 100.0;
        }
        v
    })
}

pub fn format_cputime_ticks(utime_ticks: u64, stime_ticks: u64) -> String {
    let total = utime_ticks.saturating_add(stime_ticks);
    let hz = hz();
    let secs = (total as f64 / hz).floor() as u64;
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3600;
    let rem2 = rem % 3600;
    let mins = rem2 / 60;
    let s = rem2 % 60;
    if days > 0 {
        format!("{}-{:02}:{:02}:{:02}", days, hours, mins, s)
    } else {
        format!("{:02}:{:02}:{:02}", hours, mins, s)
    }
}

#[cfg(target_os = "linux")]
pub fn gid_by_name(name: &str) -> Option<u32> {
    use std::ffi::CString;
    unsafe {
        let c = CString::new(name).ok()?;
        let ent = libc::getgrnam(c.as_ptr());
        if ent.is_null() {
            None
        } else {
            Some((*ent).gr_gid as u32)
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn gid_by_name(_name: &str) -> Option<u32> {
    None
}

#[cfg(target_os = "linux")]
pub fn uid_by_name(name: &str) -> Option<u32> {
    use std::ffi::CString;
    unsafe {
        let c = CString::new(name).ok()?;
        let ent = libc::getpwnam(c.as_ptr());
        if ent.is_null() {
            None
        } else {
            Some((*ent).pw_uid as u32)
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn uid_by_name(_name: &str) -> Option<u32> {
    None
}

#[cfg(target_os = "linux")]
pub fn sched_class_code(pid: i32) -> Option<String> {
    unsafe {
        let pol = libc::sched_getscheduler(pid as libc::pid_t);
        if pol < 0 {
            return None;
        }
        let s = match pol {
            x if x == libc::SCHED_OTHER => "TS",
            x if x == libc::SCHED_FIFO => "FF",
            x if x == libc::SCHED_RR => "RR",
            x if x == libc::SCHED_BATCH => "B",
            x if x == libc::SCHED_IDLE => "IDL",
            6 => "DLN",
            _ => "?",
        };
        Some(s.to_string())
    }
}

#[cfg(target_os = "linux")]
pub fn screen_cols() -> usize {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        for &fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO, libc::STDIN_FILENO].iter() {
            if libc::isatty(fd) == 1 {
                if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 {
                    if ws.ws_col > 0 {
                        return ws.ws_col as usize;
                    }
                }
            }
        }
    }
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(80)
}

#[cfg(not(target_os = "linux"))]
pub fn screen_cols() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(80)
}

#[cfg(not(target_os = "linux"))]
pub fn sched_class_code(_pid: i32) -> Option<String> {
    None
}

pub fn pagesize() -> usize {
    unsafe {
        let ps = libc::sysconf(libc::_SC_PAGESIZE);
        if ps <= 0 {
            4096
        } else {
            ps as usize
        }
    }
}

pub fn uptime_secs() -> Option<f64> {
    match std::fs::read_to_string("/proc/uptime") {
        Ok(s) => {
            let mut it = s.split_whitespace();
            if let Some(first) = it.next() {
                if let Ok(v) = first.parse::<f64>() {
                    return Some(v);
                }
            }
            None
        }
        Err(_) => None,
    }
}
