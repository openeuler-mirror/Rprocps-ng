use crate::cli::Cli;
use crate::units;
use crate::format::LowHigh;
use std::io::Write;

pub fn run(cli: &Cli) {
    let iterations = match cli.refresh_interval {
        Some(_) => cli.count.unwrap_or(1),
        None => 1,
    };
    if iterations > 1 {
        let mut buf = Vec::with_capacity(256);
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        for _ in 0..iterations {
            render_once_to(&mut buf, cli);
            let _ = out.write_all(&buf);
            if let Some(s) = cli.refresh_interval {
                if s > 0.0 {
                    std::thread::sleep(std::time::Duration::from_secs_f64(s));
                }
            }
        }
    } else {
        let stdout = std::io::stdout();
        let out = stdout.lock();
        render_once(out, cli);
    }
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
            let _ = crate::format::format_free_output(&mut w, &stats, cli.human_readable, cli.si, lohi.as_ref(), cli.total);
        }
    }
}

fn render_once_to(buf: &mut Vec<u8>, cli: &Cli) {
    buf.clear();
    let mut cursor = std::io::Cursor::new(buf);
    render_once(&mut cursor, cli);
}