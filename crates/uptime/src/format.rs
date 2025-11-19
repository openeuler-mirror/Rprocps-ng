use libc::{localtime_r, time, time_t};

pub fn now_hms() -> (i32, i32, i32) {
    unsafe {
        let t: time_t = time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        localtime_r(&t, &mut tm);
        (tm.tm_hour, tm.tm_min, tm.tm_sec)
    }
}

pub fn now_epoch() -> i64 {
    unsafe { time(std::ptr::null_mut()) as i64 }
}

pub fn format_uptime(uptime_secs: f64) -> String {
    let secs = if uptime_secs.is_finite() && uptime_secs >= 0.0 {
        uptime_secs as u64
    } else {
        0
    };
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let minutes = (rem % 3_600) / 60;
    if days > 0 {
        if days == 1 {
            format!("up {} day, {:>2}:{:02}", days, hours, minutes)
        } else {
            format!("up {} days, {:>2}:{:02}", days, hours, minutes)
        }
    } else if hours > 0 {
        format!("up {:>2}:{:02}", hours, minutes)
    } else {
        format!("up {} min", minutes)
    }
}

pub fn format_line(uptime_secs: f64, users: u32, av1: f64, av5: f64, av15: f64) -> String {
    let (h, m, s) = now_hms();
    let up = format_uptime(uptime_secs);
    let users_text = if users == 1 {
        "1 user".to_string()
    } else {
        format!("{} users", users)
    };
    format!(
        " {:02}:{:02}:{:02} {},  {},  load average: {:.2}, {:.2}, {:.2}",
        h, m, s, up, users_text, av1, av5, av15
    )
}

pub fn format_pretty(uptime_secs: f64) -> String {
    let secs = if uptime_secs.is_finite() && uptime_secs >= 0.0 {
        uptime_secs as u64
    } else {
        0
    };
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let minutes = (rem % 3_600) / 60;
    let mut parts = Vec::new();
    if days > 0 {
        if days == 1 {
            parts.push("1 day".to_string());
        } else {
            parts.push(format!("{} days", days));
        }
    }
    if hours > 0 {
        if hours == 1 {
            parts.push("1 hour".to_string());
        } else {
            parts.push(format!("{} hours", hours));
        }
    }
    if minutes > 0 {
        if minutes == 1 {
            parts.push("1 minute".to_string());
        } else {
            parts.push(format!("{} minutes", minutes));
        }
    }
    if parts.is_empty() {
        return "up less than a minute".to_string();
    }
    format!("up {}", parts.join(", "))
}

pub fn format_raw(
    epoch_secs: i64,
    uptime_secs: f64,
    users: u32,
    av1: f64,
    av5: f64,
    av15: f64,
) -> String {
    format!(
        "{} {:.6} {} {:.2} {:.2} {:.2}",
        epoch_secs,
        if uptime_secs.is_finite() {
            uptime_secs
        } else {
            0.0
        },
        users,
        av1,
        av5,
        av15
    )
}

pub fn format_since(epoch_secs: u64) -> String {
    unsafe {
        let t: time_t = epoch_secs as time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        localtime_r(&t, &mut tm);
        let year = tm.tm_year + 1900;
        let mon = tm.tm_mon + 1;
        let day = tm.tm_mday;
        let h = tm.tm_hour;
        let m = tm.tm_min;
        let s = tm.tm_sec;
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            year, mon, day, h, m, s
        )
    }
}
