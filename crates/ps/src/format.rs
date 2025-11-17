pub struct Row {
    pub pid: i32,
    pub tty: String,
    pub time: String,
    pub cmd: String,
}

pub fn print_default(rows: &[Row]) {
    println!("{:>7} {:<7} {:>9} {}", "PID", "TTY", "TIME", "CMD");
    for r in rows {
        println!("{:>7} {:<7} {:>9} {}", r.pid, r.tty, r.time, r.cmd);
    }
}