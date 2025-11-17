use crate::cli;

pub fn run(cli: &cli::Cli) {
    let use_container = cli.container || libprocps_rs::compat::container_env_enabled();
    let uptime_secs = if use_container {
        match libprocps_rs::sysinfo::uptime::read_container_uptime() {
            Ok(s) => s,
            Err(_) => match libprocps_rs::sysinfo::uptime::read_uptime() { Ok(u) => u.uptime_secs, Err(_) => 0.0 },
        }
    } else {
        match libprocps_rs::sysinfo::uptime::read_uptime() { Ok(u) => u.uptime_secs, Err(_) => 0.0 }
    };
    if cli.since {
        let btime = match libprocps_rs::procfs::stat::read_btime() { Ok(v) => v, Err(_) => 0 };
        let s = crate::format::format_since(btime);
        println!("{}", s);
        return;
    }
    if cli.raw {
        let epoch = crate::format::now_epoch();
        let (av1, av5, av15) = match libprocps_rs::sysinfo::uptime::read_loadavg() {
            Ok(l) => (l.av1, l.av5, l.av15),
            Err(_) => (0.0, 0.0, 0.0),
        };
        let users = match libprocps_rs::sysinfo::users::users() { Ok(n) => n, Err(_) => 0 };
        let s = crate::format::format_raw(epoch, uptime_secs, users, av1, av5, av15);
        println!("{}", s);
        return;
    }
    if cli.pretty {
        let s = crate::format::format_pretty(uptime_secs);
        println!("{}", s);
        return;
    }
    let (av1, av5, av15) = match libprocps_rs::sysinfo::uptime::read_loadavg() {
        Ok(l) => (l.av1, l.av5, l.av15),
        Err(_) => (0.0, 0.0, 0.0),
    };
    let users = match libprocps_rs::sysinfo::users::users() { Ok(n) => n, Err(_) => 0 };
    let line = crate::format::format_line(uptime_secs, users, av1, av5, av15);
    println!("{}", line);
}