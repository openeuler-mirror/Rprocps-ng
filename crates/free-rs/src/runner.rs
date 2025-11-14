use crate::cli::Cli;
use crate::units;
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

fn build_stats(cli: &Cli) -> Option<libprocps_rs::sysinfo::memory::MemoryStats> {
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
    Some(stats)
}

fn render_once<W: std::io::Write>(mut w: W, cli: &Cli) {
    if let Some(stats) = build_stats(cli) {
        let _ = crate::format::format_free_output(&mut w, &stats, cli.human_readable, cli.si);
    }
}

fn render_once_to(buf: &mut Vec<u8>, cli: &Cli) {
    buf.clear();
    let mut cursor = std::io::Cursor::new(buf);
    render_once(&mut cursor, cli);
}