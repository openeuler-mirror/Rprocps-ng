use crate::cli;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Default, Raw, Since, Pretty }

fn decide_mode_info() -> (Mode, Option<usize>, bool) {
    let mut last_raw: Option<usize> = None;
    let mut last_since: Option<usize> = None;
    let mut last_pretty: Option<usize> = None;
    let mut container_positions: Vec<usize> = Vec::new();
    for (i, a) in std::env::args().enumerate() {
        match a.as_str() {
            "-r" | "--raw" => last_raw = Some(i),
            "-s" | "--since" => last_since = Some(i),
            "-p" | "--pretty" => last_pretty = Some(i),
            "-c" | "--container" => container_positions.push(i),
            _ => {}
        }
    }
    let mode = match (last_raw, last_since) {
        (Some(ir), Some(is)) => if ir > is { Mode::Raw } else { Mode::Since },
        (Some(_), None) => Mode::Raw,
        (None, Some(_)) => Mode::Since,
        (None, None) => if last_pretty.is_some() { Mode::Pretty } else { Mode::Default },
    };
    let mode_pos = match mode { Mode::Raw => last_raw, Mode::Since => last_since, _ => None };
    let mut container_before_mode = std::env::var_os("PROCPS_CONTAINER").is_some();
    if let Some(mp) = mode_pos {
        if container_positions.iter().any(|&cp| cp < mp) { container_before_mode = true; }
    }
    (mode, mode_pos, container_before_mode)
}

pub fn run(cli: &cli::Cli) {
    let use_container = cli.container || libprocps_rs::compat::container_env_enabled();
    let sys_uptime_secs = match libprocps_rs::sysinfo::uptime::read_uptime() { Ok(u) => u.uptime_secs, Err(_) => 0.0 };
    let (mode, _pos, container_before_mode) = decide_mode_info();
    if mode == Mode::Since {
        if container_before_mode {
            let cu = match libprocps_rs::sysinfo::uptime::read_container_uptime() { Ok(v) => v, Err(_) => 0.0 };
            let epoch = crate::format::now_epoch();
            let since_epoch = (epoch as f64 - cu).max(0.0) as u64;
            let s = crate::format::format_since(since_epoch);
            println!("{}", s);
            return;
        } else {
            let btime = match libprocps_rs::procfs::stat::read_btime() { Ok(v) => v, Err(_) => 0 };
            let s = crate::format::format_since(btime);
            println!("{}", s);
            return;
        }
    }
    if mode == Mode::Raw {
        let epoch = crate::format::now_epoch();
        let (av1, av5, av15) = match libprocps_rs::sysinfo::uptime::read_loadavg() {
            Ok(l) => (l.av1, l.av5, l.av15),
            Err(_) => (0.0, 0.0, 0.0),
        };
        let users = match libprocps_rs::sysinfo::users::users() { Ok(n) => n, Err(_) => 0 };
        let s = crate::format::format_raw(epoch, sys_uptime_secs, users, av1, av5, av15);
        println!("{}", s);
        return;
    }
    let uptime_secs = if use_container {
        match libprocps_rs::sysinfo::uptime::read_container_uptime() {
            Ok(s) => s,
            Err(_) => sys_uptime_secs,
        }
    } else {
        sys_uptime_secs
    };
    if mode == Mode::Pretty {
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