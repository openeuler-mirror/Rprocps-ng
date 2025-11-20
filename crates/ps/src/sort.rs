use crate::format::Row;

pub fn apply_sort(rows: &mut [Row], keys: &[String]) {
    use std::cmp::Ordering;
    let mut specs: Vec<(String, bool)> = Vec::new();
    for k in keys {
        for part in k.split(',') {
            if part.is_empty() {
                continue;
            }
            let (asc, name) = if let Some(rest) = part.strip_prefix('+') {
                (true, rest.to_string())
            } else if let Some(rest) = part.strip_prefix('-') {
                (false, rest.to_string())
            } else {
                (true, part.to_string())
            };
            specs.push((name.to_lowercase(), asc));
        }
    }
    if specs.is_empty() {
        return;
    }
    rows.sort_by(|a, b| {
        for (name, asc) in &specs {
            let ord = match name.as_str() {
                "pid" => a.pid.cmp(&b.pid),
                "ppid" => opt_cmp(&a.ppid, &b.ppid),
                "uid" | "euid" => opt_cmp_u32(&a.uid, &b.uid),
                "pri" | "priority" => opt_cmp_i32(&a.pri, &b.pri),
                "ni" | "nice" => opt_cmp_i32(&a.ni, &b.ni),
                "vsz" => opt_cmp_u64(&a.vsz_kib, &b.vsz_kib),
                "rss" => opt_cmp_u64(&a.rss_kib, &b.rss_kib),
                "wchan" => opt_cmp_str(&a.wchan, &b.wchan),
                "stat" | "state" => opt_cmp_str(&a.stat, &b.stat),
                "tty" => a.tty.cmp(&b.tty),
                "time" => opt_cmp_u64(&time_secs(a), &time_secs(b)),
                "pcpu" => opt_cmp_i32(&a.c_pcpu, &b.c_pcpu),
                "lwp" | "spid" => opt_cmp_i32(&a.lwp, &b.lwp),
                "nlwp" => opt_cmp_i32(&a.nlwp, &b.nlwp),
                "cls" | "class" => opt_cmp_str(&a.cls, &b.cls),
                "comm" => a.cmd.cmp(&b.cmd),
                "cmd" | "command" => {
                    let ac = a.cmd_full.as_deref().unwrap_or(&a.cmd);
                    let bc = b.cmd_full.as_deref().unwrap_or(&b.cmd);
                    ac.cmp(bc)
                }
                _ => Ordering::Equal,
            };
            if ord != Ordering::Equal {
                return if *asc { ord } else { ord.reverse() };
            }
        }
        a.pid.cmp(&b.pid)
    });
}

fn time_secs(r: &Row) -> Option<u64> {
    parse_time(&r.time)
}

fn parse_time(s: &str) -> Option<u64> {
    let mut days = 0u64;
    let rest = if let Some((d, tail)) = s.split_once('-') {
        days = d.parse::<u64>().ok()?;
        tail
    } else {
        s
    };
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() == 2 {
        let m = parts[0].parse::<u64>().ok()?;
        let sec = parts[1].parse::<u64>().ok()?;
        Some(days * 86_400 + m * 60 + sec)
    } else if parts.len() == 3 {
        let h = parts[0].parse::<u64>().ok()?;
        let m = parts[1].parse::<u64>().ok()?;
        let sec = parts[2].parse::<u64>().ok()?;
        Some(days * 86_400 + h * 3600 + m * 60 + sec)
    } else {
        None
    }
}

fn opt_cmp<T: Ord>(a: &Option<T>, b: &Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(av), Some(bv)) => av.cmp(bv),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}
fn opt_cmp_i32(a: &Option<i32>, b: &Option<i32>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_u32(a: &Option<u32>, b: &Option<u32>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_u64(a: &Option<u64>, b: &Option<u64>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_str(a: &Option<String>, b: &Option<String>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
