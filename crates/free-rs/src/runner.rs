use crate::cli::Cli;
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
            let mi = match libprocps_rs::procfs::meminfo::read_meminfo() {
                Ok(m) => m,
                Err(_) => {
                    return;
                }
            };
            let stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
            buf.clear();
            {
                let mut cursor = std::io::Cursor::new(&mut buf);
                let _ = crate::format::format_free_output(&mut cursor, &stats, cli.human_readable);
            }
            let _ = out.write_all(&buf);
            if let Some(s) = cli.refresh_interval {
                if s > 0.0 {
                    std::thread::sleep(std::time::Duration::from_secs_f64(s));
                }
            }
        }
    } else {
        let mi = match libprocps_rs::procfs::meminfo::read_meminfo() {
            Ok(m) => m,
            Err(_) => {
                return;
            }
        };
        let stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        let _ = crate::format::format_free_output(&mut out, &stats, cli.human_readable);
    }
}