use libprocps_rs::sysinfo::memory::MemoryStats;

pub fn format_free_output<W: std::io::Write>(mut w: W, stats: &MemoryStats, _human_readable: bool) -> std::io::Result<()> {
    write!(w, "               total        used        free      shared  buff/cache   available\n")?;
    write!(
        w,
        "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n",
        stats.total, stats.used, stats.free, stats.shared, stats.buff_cache, stats.available
    )?;
    write!(
        w,
        "Swap:   {:>12}{:>12}{:>12}\n",
        stats.swap_total, stats.swap_used, stats.swap_free
    )?;
    Ok(())
}