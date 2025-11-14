use crate::cli::Cli;
use crate::units;
use crate::format::{LowHigh, CommitStats};
use std::io::Write;

pub fn run(cli: &Cli) {
    if let Some(s) = cli.refresh_interval {
        if s > 0.0 {
            let mut buf = Vec::with_capacity(256);
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            match cli.count {
                Some(n) => {
                    for i in 0..n {
                        render_once_to(&mut buf, cli);
                        let _ = out.write_all(&buf);
                        let _ = out.flush();
                        if i + 1 < n {
                            if !cli.line { let _ = writeln!(out); }
                            std::thread::sleep(std::time::Duration::from_secs_f64(s));
                        }
                    }
                }
                None => {
                    loop {
                        render_once_to(&mut buf, cli);
                        let _ = out.write_all(&buf);
                        let _ = out.flush();
                        if !cli.line { let _ = writeln!(out); }
                        std::thread::sleep(std::time::Duration::from_secs_f64(s));
                    }
                }
            }
            return;
        }
    }
    if let Some(n) = cli.count {
        if n > 1 {
            let mut buf = Vec::with_capacity(256);
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            for i in 0..n {
                render_once_to(&mut buf, cli);
                let _ = out.write_all(&buf);
                let _ = out.flush();
                if i + 1 < n {
                    if !cli.line { let _ = writeln!(out); }
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            }
            return;
        }
    }
    let stdout = std::io::stdout();
    let out = stdout.lock();
    render_once(out, cli);
}

fn build_stats(cli: &Cli) -> Option<(libprocps_rs::sysinfo::memory::MemoryStats, libprocps_rs::procfs::meminfo::MemInfo)> {
    let mi = match libprocps_rs::procfs::meminfo::read_meminfo() {
        Ok(m) => m,
        Err(_) => {
            return None;
        }
    };
    let mut stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
    if !cli.human_readable {
        let unit = units::selected_unit(cli);
        units::apply_unit(&mut stats, unit);
    }
    Some((stats, mi))
}

fn render_once<W: std::io::Write>(mut w: W, cli: &Cli) {
    if let Some((stats, mi)) = build_stats(cli) {
        if cli.line {
            let _ = crate::format::format_free_line_output(&mut w, &stats, cli.human_readable, cli.si);
        } else {
            let mut lohi: Option<LowHigh> = None;
            let mut committed: Option<CommitStats> = None;
            let mut wide: Option<crate::format::WideMem> = None;
            if cli.lohi {
                let mut lt = if mi.low_total > 0 { mi.low_total } else if mi.high_total > 0 { mi.mem_total.saturating_sub(mi.high_total) } else { mi.mem_total };
                let mut lf = if mi.low_free > 0 { mi.low_free } else if mi.high_free > 0 { mi.mem_free.saturating_sub(mi.high_free) } else { mi.mem_free };
                let mut ht = mi.high_total;
                let mut hf = mi.high_free;
                if !cli.human_readable {
                    let unit = units::selected_unit(cli);
                    lt = units::scale_value_kib(lt, unit.clone());
                    lf = units::scale_value_kib(lf, unit.clone());
                    ht = units::scale_value_kib(ht, unit.clone());
                    hf = units::scale_value_kib(hf, unit.clone());
                }
                let lu = lt.saturating_sub(lf);
                let hu = ht.saturating_sub(hf);
                lohi = Some(LowHigh { low_total: lt, low_used: lu, low_free: lf, high_total: ht, high_used: hu, high_free: hf });
            }
            if cli.wide {
                let mut buffers = mi.buffers;
                let mut cache = mi.cached.saturating_add(mi.sreclaimable);
                if !cli.human_readable {
                    let unit = units::selected_unit(cli);
                    buffers = units::scale_value_kib(buffers, unit.clone());
                    cache = units::scale_value_kib(cache, unit.clone());
                }
                wide = Some(crate::format::WideMem { buffers, cache });
            }
            if cli.committed {
                let mut limit = mi.commit_limit;
                let mut used = mi.committed_as;
                if !cli.human_readable {
                    let unit = units::selected_unit(cli);
                    limit = units::scale_value_kib(limit, unit.clone());
                    used = units::scale_value_kib(used, unit.clone());
                }
                let free = limit.saturating_sub(used);
                committed = Some(CommitStats { limit, committed: used, free });
            }
            let _ = crate::format::format_free_output(&mut w, &stats, cli.human_readable, cli.si, lohi.as_ref(), cli.total, committed.as_ref(), wide.as_ref());
        }
    }
}

fn render_once_to(buf: &mut Vec<u8>, cli: &Cli) {
    buf.clear();
    let mut cursor = std::io::Cursor::new(buf);
    render_once(&mut cursor, cli);
}