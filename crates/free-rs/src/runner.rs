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
            let mut stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
            if cli.bytes {
                stats.total = stats.total.saturating_mul(1024);
                stats.used = stats.used.saturating_mul(1024);
                stats.free = stats.free.saturating_mul(1024);
                stats.shared = stats.shared.saturating_mul(1024);
                stats.buff_cache = stats.buff_cache.saturating_mul(1024);
                stats.available = stats.available.saturating_mul(1024);
                stats.swap_total = stats.swap_total.saturating_mul(1024);
                stats.swap_used = stats.swap_used.saturating_mul(1024);
                stats.swap_free = stats.swap_free.saturating_mul(1024);
            } else if cli.kilo {
                stats.total = stats.total.saturating_mul(1024) / 1000;
                stats.used = stats.used.saturating_mul(1024) / 1000;
                stats.free = stats.free.saturating_mul(1024) / 1000;
                stats.shared = stats.shared.saturating_mul(1024) / 1000;
                stats.buff_cache = stats.buff_cache.saturating_mul(1024) / 1000;
                stats.available = stats.available.saturating_mul(1024) / 1000;
                stats.swap_total = stats.swap_total.saturating_mul(1024) / 1000;
                stats.swap_used = stats.swap_used.saturating_mul(1024) / 1000;
                stats.swap_free = stats.swap_free.saturating_mul(1024) / 1000;
            } else if cli.mebi {
                stats.total = stats.total / 1024;
                stats.used = stats.used / 1024;
                stats.free = stats.free / 1024;
                stats.shared = stats.shared / 1024;
                stats.buff_cache = stats.buff_cache / 1024;
                stats.available = stats.available / 1024;
                stats.swap_total = stats.swap_total / 1024;
                stats.swap_used = stats.swap_used / 1024;
                stats.swap_free = stats.swap_free / 1024;
            } else if cli.gibi {
                stats.total = stats.total / (1024 * 1024);
                stats.used = stats.used / (1024 * 1024);
                stats.free = stats.free / (1024 * 1024);
                stats.shared = stats.shared / (1024 * 1024);
                stats.buff_cache = stats.buff_cache / (1024 * 1024);
                stats.available = stats.available / (1024 * 1024);
                stats.swap_total = stats.swap_total / (1024 * 1024);
                stats.swap_used = stats.swap_used / (1024 * 1024);
                stats.swap_free = stats.swap_free / (1024 * 1024);
            }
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
        let mut stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
        if cli.bytes {
            stats.total = stats.total.saturating_mul(1024);
            stats.used = stats.used.saturating_mul(1024);
            stats.free = stats.free.saturating_mul(1024);
            stats.shared = stats.shared.saturating_mul(1024);
            stats.buff_cache = stats.buff_cache.saturating_mul(1024);
            stats.available = stats.available.saturating_mul(1024);
            stats.swap_total = stats.swap_total.saturating_mul(1024);
            stats.swap_used = stats.swap_used.saturating_mul(1024);
            stats.swap_free = stats.swap_free.saturating_mul(1024);
        } else if cli.kilo {
            stats.total = stats.total.saturating_mul(1024) / 1000;
            stats.used = stats.used.saturating_mul(1024) / 1000;
            stats.free = stats.free.saturating_mul(1024) / 1000;
            stats.shared = stats.shared.saturating_mul(1024) / 1000;
            stats.buff_cache = stats.buff_cache.saturating_mul(1024) / 1000;
            stats.available = stats.available.saturating_mul(1024) / 1000;
            stats.swap_total = stats.swap_total.saturating_mul(1024) / 1000;
            stats.swap_used = stats.swap_used.saturating_mul(1024) / 1000;
            stats.swap_free = stats.swap_free.saturating_mul(1024) / 1000;
        } else if cli.mebi {
            stats.total = stats.total / 1024;
            stats.used = stats.used / 1024;
            stats.free = stats.free / 1024;
            stats.shared = stats.shared / 1024;
            stats.buff_cache = stats.buff_cache / 1024;
            stats.available = stats.available / 1024;
            stats.swap_total = stats.swap_total / 1024;
            stats.swap_used = stats.swap_used / 1024;
            stats.swap_free = stats.swap_free / 1024;
        } else if cli.gibi {
            stats.total = stats.total / (1024 * 1024);
            stats.used = stats.used / (1024 * 1024);
            stats.free = stats.free / (1024 * 1024);
            stats.shared = stats.shared / (1024 * 1024);
            stats.buff_cache = stats.buff_cache / (1024 * 1024);
            stats.available = stats.available / (1024 * 1024);
            stats.swap_total = stats.swap_total / (1024 * 1024);
            stats.swap_used = stats.swap_used / (1024 * 1024);
            stats.swap_free = stats.swap_free / (1024 * 1024);
        }
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        let _ = crate::format::format_free_output(&mut out, &stats, cli.human_readable);
    }
}