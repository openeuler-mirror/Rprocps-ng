pub fn ensure_compat() {}

pub fn container_env_enabled() -> bool {
    std::env::var_os("PROCPS_CONTAINER").is_some()
}

static HZ: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

pub fn hz() -> f64 {
    *HZ.get_or_init(|| {
        let mut v = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
        if v <= 0.0 { v = 100.0; }
        if v < 10.0 { v = 100.0; }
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