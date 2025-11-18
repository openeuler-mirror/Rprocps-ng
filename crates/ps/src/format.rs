pub struct Row {
    pub pid: i32,
    pub tty: String,
    pub stat: Option<String>,
    pub time: String,
    pub cmd: String,
    pub cmd_full: Option<String>,
}

pub fn print_default(rows: &[Row]) {
    println!("{:>7} {:<7} {:>9} {}", "PID", "TTY", "TIME", "CMD");
    for r in rows {
        println!("{:>7} {:<7} {:>9} {}", r.pid, r.tty, r.time, r.cmd);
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