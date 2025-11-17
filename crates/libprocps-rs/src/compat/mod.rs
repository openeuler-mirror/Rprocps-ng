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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_enabled_and_disabled() {
        std::env::remove_var("PROCPS_CONTAINER");
        assert!(!container_env_enabled());

        std::env::set_var("PROCPS_CONTAINER", "1");
        assert!(container_env_enabled());

        std::env::remove_var("PROCPS_CONTAINER");
        assert!(!container_env_enabled());
    }

    #[test]
    fn hz_positive() {
        let v = hz();
        assert!(v > 0.0);
    }

    #[test]
    fn format_cputime_basic() {
        let h = hz() as u64;
        let s0 = format_cputime_ticks(0, 0);
        assert_eq!(s0, "00:00:00");
        let s65 = format_cputime_ticks(65 * h, 0);
        assert_eq!(s65, "00:01:05");
        let s3661 = format_cputime_ticks(3661 * h, 0);
        assert_eq!(s3661, "01:01:01");
    }

    #[test]
    fn format_cputime_days() {
        let h = hz() as u64;
        let v = format_cputime_ticks(25 * 3600 * h, 0);
        assert_eq!(v, "1-01:00:00");
    }
}