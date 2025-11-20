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

#[cfg(target_os = "linux")]
pub fn stdout_is_tty() -> bool {
    unsafe { libc::isatty(libc::STDOUT_FILENO) == 1 }
}

#[cfg(not(target_os = "linux"))]
pub fn screen_cols() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(80)
}

#[cfg(not(target_os = "linux"))]
pub fn stdout_is_tty() -> bool {
    unsafe { libc::isatty(libc::STDOUT_FILENO) == 1 }
}
