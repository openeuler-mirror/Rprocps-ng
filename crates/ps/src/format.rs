pub struct Row {
    pub pid: i32,
    pub lwp: Option<i32>,
    pub nlwp: Option<i32>,
    pub tty: String,
    pub stat: Option<String>,
    pub time: String,
    pub cmd: String,
    pub cmd_full: Option<String>,
    pub is_thread: bool,
}

pub fn print_default(rows: &[Row]) {
    println!("{:>7} {:<7} {:>9} {}", "PID", "TTY", "TIME", "CMD");
    for r in rows {
        if r.is_thread {
            println!("{:>7} {:<7} {:>9} {}", "-", "-", r.time, "-");
        } else {
            println!("{:>7} {:<7} {:>9} {}", r.pid, r.tty, r.time, r.cmd);
        }
    }
}

pub fn print_bsd_a(rows: &[Row]) {
    println!("{:>7} {:<8} {:<4} {:>6} {}", "PID", "TTY", "STAT", "TIME", "COMMAND");
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        println!("{:>7} {:<8} {:<4} {:>6} {}", r.pid, r.tty, stat, r.time, cmd);
    }
}

pub fn print_threads_l(rows: &[Row]) {
    println!("{:>7} {:>5} {:>5} {:<8} {:<4} {:>6} {}", "PID", "LWP", "NLWP", "TTY", "STAT", "TIME", "COMMAND");
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let lwp = r.lwp.unwrap_or(0);
        let nlwp = r.nlwp.unwrap_or(0);
        println!("{:>7} {:>5} {:>5} {:<8} {:<4} {:>6} {}", r.pid, lwp, nlwp, r.tty, stat, r.time, cmd);
    }
}

pub fn print_threads_default(rows: &[Row]) {
    println!("{:>7} {:>7} {:<7} {:>9} {}", "PID", "LWP", "TTY", "TIME", "CMD");
    for r in rows {
        let lwp = r.lwp.unwrap_or(r.pid);
        println!("{:>7} {:>7} {:<7} {:>9} {}", r.pid, lwp, r.tty, r.time, r.cmd);
    }
}

pub fn print_threads_spid_default(rows: &[Row]) {
    println!("{:>7} {:>7} {:<7} {:>9} {}", "PID", "SPID", "TTY", "TIME", "CMD");
    for r in rows {
        let spid = r.lwp.unwrap_or(r.pid);
        println!("{:>7} {:>7} {:<7} {:>9} {}", r.pid, spid, r.tty, r.time, r.cmd);
    }
}

pub fn print_threads_spid(rows: &[Row]) {
    println!("{:>7} {:>7} {:<8} {:<4} {:>6} {}", "PID", "SPID", "TTY", "STAT", "TIME", "COMMAND");
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let spid = r.lwp.unwrap_or(r.pid);
        println!("{:>7} {:>7} {:<8} {:<4} {:>6} {}", r.pid, spid, r.tty, stat, r.time, cmd);
    }
}