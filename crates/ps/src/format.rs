pub struct Row {
    pub pid: i32,
    pub lwp: Option<i32>,
    pub nlwp: Option<i32>,
    pub pri: Option<i32>,
    pub ni: Option<i32>,
    pub cls: Option<String>,
    pub flags: Option<i32>,
    pub state_char: Option<char>,
    pub uid: Option<u32>,
    pub ppid: Option<i32>,
    pub c_pcpu: Option<i32>,
    pub addr: Option<String>,
    pub sz_pages: Option<u64>,
    pub vsz_kib: Option<u64>,
    pub rss_kib: Option<u64>,
    pub wchan: Option<String>,
    pub tty: String,
    pub stat: Option<String>,
    pub time: String,
    pub cmd: String,
    pub cmd_full: Option<String>,
    pub is_thread: bool,
}

pub fn print_default(rows: &[Row]) {
    println!("{:>7} {:<7} {:>9} CMD", "PID", "TTY", "TIME");
    for r in rows {
        if r.is_thread {
            println!("{:>7} {:<7} {:>9} -", "-", "-", r.time);
        } else {
            println!("{:>7} {:<7} {:>9} {}", r.pid, r.tty, r.time, r.cmd);
        }
    }
}

pub fn print_bsd_a(rows: &[Row]) {
    println!(
        "{:>7} {:<8} {:<4} {:>6} COMMAND",
        "PID", "TTY", "STAT", "TIME"
    );
    let cols: usize = libproc::compat::screen_cols();
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let prefix = format!("{:>7} {:<8} {:<4} {:>6} ", r.pid, r.tty, stat, r.time);
        let remain = cols.saturating_sub(prefix.len());
        let mut body = cmd.to_string();
        if body.len() > remain {
            body.truncate(remain);
        }
        println!("{}{}", prefix, body);
    }
}

pub fn print_threads_l(rows: &[Row]) {
    println!(
        "{:>7} {:>5} {:>5} {:<8} {:<4} {:>6} COMMAND",
        "PID", "LWP", "NLWP", "TTY", "STAT", "TIME"
    );
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let lwp = r.lwp.unwrap_or(0);
        let nlwp = r.nlwp.unwrap_or(0);
        println!(
            "{:>7} {:>5} {:>5} {:<8} {:<4} {:>6} {}",
            r.pid, lwp, nlwp, r.tty, stat, r.time, cmd
        );
    }
}

pub fn print_threads_default(rows: &[Row]) {
    println!("{:>7} {:>7} {:<7} {:>9} CMD", "PID", "LWP", "TTY", "TIME");
    for r in rows {
        let lwp = r.lwp.unwrap_or(r.pid);
        println!(
            "{:>7} {:>7} {:<7} {:>9} {}",
            r.pid, lwp, r.tty, r.time, r.cmd
        );
    }
}

pub fn print_threads_spid_default(rows: &[Row]) {
    println!("{:>7} {:>7} {:<7} {:>9} CMD", "PID", "SPID", "TTY", "TIME");
    for r in rows {
        let spid = r.lwp.unwrap_or(r.pid);
        println!(
            "{:>7} {:>7} {:<7} {:>9} {}",
            r.pid, spid, r.tty, r.time, r.cmd
        );
    }
}

pub fn print_threads_spid(rows: &[Row]) {
    println!(
        "{:>7} {:>7} {:<8} {:<4} {:>6} COMMAND",
        "PID", "SPID", "TTY", "STAT", "TIME"
    );
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let spid = r.lwp.unwrap_or(r.pid);
        println!(
            "{:>7} {:>7} {:<8} {:<4} {:>6} {}",
            r.pid, spid, r.tty, stat, r.time, cmd
        );
    }
}

pub fn print_long(rows: &[Row]) {
    println!("F S   UID     PID    PPID  C PRI  NI ADDR SZ WCHAN  TTY        TIME CMD");
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri = r.pri.unwrap_or(0) + 60;
        let ni = r.ni.unwrap_or(0);
        let c = r.c_pcpu.unwrap_or(0);
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let mut w = r.wchan.as_deref().unwrap_or("-").to_string();
        if w.len() > 6 {
            w = w[..6].to_string();
        }
        let fsum = match r.flags {
            Some(fl) => {
                (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 })
                    + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 })
            }
            None => 0,
        };
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        println!(
            "{:>1} {:>1} {:>5} {:>7} {:>7} {:>2} {:>3} {:>3} {:>1} {:>5} {:<6} {:<6} {:>8} {}",
            fsum, s, uid, r.pid, ppid, c, pri, ni, addr, sz, w, r.tty, r.time, cmd
        );
    }
}

pub fn print_long_c(rows: &[Row]) {
    println!("F S   UID     PID    PPID CLS PRI ADDR SZ WCHAN  TTY        TIME CMD");
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_raw = r.pri.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let mut w = r.wchan.as_deref().unwrap_or("-").to_string();
        if w.len() > 6 {
            w = w[..6].to_string();
        }
        let fsum = match r.flags {
            Some(fl) => {
                (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 })
                    + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 })
            }
            None => 0,
        };
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        println!(
            "{:>1} {:>1} {:>5} {:>7} {:>7} {:<3} {:>3} {:>1} {:>5} {:<6} {:<6} {:>8} {}",
            fsum, s, uid, r.pid, ppid, cls, pri_raw, addr, sz, w, r.tty, r.time, cmd
        );
    }
}

pub fn print_bsd_long(rows: &[Row]) {
    println!("F   UID     PID    PPID PRI  NI    VSZ   RSS WCHAN  STAT TTY        TIME COMMAND");
    let cols: usize = libproc::compat::screen_cols();
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let mut w = r.wchan.as_deref().unwrap_or("-").to_string();
        if w.len() > 6 {
            w = w[..6].to_string();
        }
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let fsum = match r.flags {
            Some(fl) => {
                (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 })
                    + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 })
            }
            None => 0,
        };
        let prefix = format!(
            "{:>1} {:>5} {:>7} {:>7} {:>3} {:>3} {:>6}{:>6} {:<6} {:<4} {:<8} {:>6} ",
            fsum, uid, r.pid, ppid, pri_disp, ni, vsz, rss, w, stat, r.tty, r.time
        );
        let remain = cols.saturating_sub(prefix.len());
        let mut body = cmd.to_string();
        if body.len() > remain {
            body.truncate(remain);
        }
        println!("{}{}", prefix, body);
    }
}

pub fn print_bsd_long_c(rows: &[Row]) {
    println!(
        "F   UID     PID    PPID CLS PRI  NI    VSZ   RSS WCHAN  STAT TTY        TIME COMMAND"
    );
    let cols: usize = libproc::compat::screen_cols();
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let mut w = r.wchan.as_deref().unwrap_or("-").to_string();
        if w.len() > 6 {
            w = w[..6].to_string();
        }
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let fsum = match r.flags {
            Some(fl) => {
                (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 })
                    + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 })
            }
            None => 0,
        };
        let prefix = format!(
            "{:>1} {:>5} {:>7} {:>7} {:<3} {:>3} {:>3} {:>6}{:>6} {:<6} {:<4} {:<8} {:>6} ",
            fsum, uid, r.pid, ppid, cls, pri_disp, ni, vsz, rss, w, stat, r.tty, r.time
        );
        let remain = cols.saturating_sub(prefix.len());
        let mut body = cmd.to_string();
        if body.len() > remain {
            body.truncate(remain);
        }
        println!("{}{}", prefix, body);
    }
}
