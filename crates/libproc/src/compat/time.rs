use super::sys::hz;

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
