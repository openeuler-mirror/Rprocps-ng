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

#[cfg(not(target_os = "linux"))]
pub fn sched_class_code(_pid: i32) -> Option<String> {
    None
}
