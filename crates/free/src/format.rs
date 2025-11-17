use libprocps_rs::sysinfo::memory;

pub struct LowHigh {
    pub low_total: u64,
    pub low_used: u64,
    pub low_free: u64,
    pub high_total: u64,
    pub high_used: u64,
    pub high_free: u64,
}

pub struct CommitStats {
    pub limit: u64,
    pub committed: u64,
    pub free: u64,
}

pub struct WideMem {
    pub buffers: u64,
    pub cache: u64,
}

pub struct Totals {
    pub tt: u64,
    pub tu: u64,
    pub tf: u64,
}

fn humanize_kib(v_kib: u64, si: bool) -> String {
    if v_kib == 0 { return "0B".to_string(); }
    let bytes = v_kib.saturating_mul(1024);
    if si {
        const K: f64 = 1_000.0;
        const M: f64 = 1_000_000.0;
        const G: f64 = 1_000_000_000.0;
        const T: f64 = 1_000_000_000_000.0;
        const P: f64 = 1_000_000_000_000_000.0;
        let b = bytes as f64;
        if b >= P { let v = b / P; return if v < 10.0 { format!("{:.1}P", (v*10.0).round()/10.0) } else { format!("{:.0}P", v.floor()) }; }
        if b >= T { let v = b / T; return if v < 10.0 { format!("{:.1}T", (v*10.0).round()/10.0) } else { format!("{:.0}T", v.floor()) }; }
        if b >= G { let v = b / G; return if v < 10.0 { format!("{:.1}G", (v*10.0).round()/10.0) } else { format!("{:.0}G", v.floor()) }; }
        if b >= M { let v = b / M; return if v < 10.0 { format!("{:.1}M", (v*10.0).round()/10.0) } else { format!("{:.0}M", v.floor()) }; }
        let v = b / K; return if v < 10.0 { format!("{:.1}K", (v*10.0).round()/10.0) } else { format!("{:.0}K", v.floor()) };
    } else {
        const K: f64 = 1024.0;
        const M: f64 = 1024.0 * 1024.0;
        const G: f64 = 1024.0 * 1024.0 * 1024.0;
        const T: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
        const P: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0;
        let b = bytes as f64;
        if b >= P { let v = b / P; return if v < 10.0 { format!("{:.1}Pi", (v*10.0).round()/10.0) } else { format!("{:.0}Pi", v.floor()) }; }
        if b >= T { let v = b / T; return if v < 10.0 { format!("{:.1}Ti", (v*10.0).round()/10.0) } else { format!("{:.0}Ti", v.floor()) }; }
        if b >= G { let v = b / G; return if v < 10.0 { format!("{:.1}Gi", (v*10.0).round()/10.0) } else { format!("{:.0}Gi", v.floor()) }; }
        if b >= M { let v = b / M; return if v < 10.0 { format!("{:.1}Mi", (v*10.0).round()/10.0) } else { format!("{:.0}Mi", v.floor()) }; }
        let v = b / K; return if v < 10.0 { format!("{:.1}Ki", (v*10.0).round()/10.0) } else { format!("{:.0}Ki", v.floor()) };
    }
}

pub fn format_free_output<W: std::io::Write>(mut w: W, stats: &memory::MemoryStats, human_readable: bool, si: bool, lohi: Option<&LowHigh>, show_total: bool, committed: Option<&CommitStats>, wide: Option<&WideMem>, totals: Option<&Totals>) -> std::io::Result<()> {
    if wide.is_some() {
        write!(w, "               total        used        free      shared     buffers       cache   available\n")?;
    } else {
        write!(w, "               total        used        free      shared  buff/cache   available\n")?;
    }
    if human_readable {
        let t = humanize_kib(stats.total, si);
        let u = humanize_kib(stats.used, si);
        let f = humanize_kib(stats.free, si);
        let s = humanize_kib(stats.shared, si);
        let b = match wide {
            Some(wm) => humanize_kib(wm.buffers, si),
            None => humanize_kib(stats.buff_cache, si),
        };
        let c = match wide {
            Some(wm) => humanize_kib(wm.cache, si),
            None => String::new(),
        };
        let a = humanize_kib(stats.available, si);
        if wide.is_some() {
            write!(w, "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n", t, u, f, s, b, c, a)?;
        } else {
            write!(w, "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n", t, u, f, s, b, a)?;
        }
        if let Some(lh) = lohi {
            let lt = humanize_kib(lh.low_total, si);
            let lu = humanize_kib(lh.low_used, si);
            let lf = humanize_kib(lh.low_free, si);
            write!(w, "Low:    {:>12}{:>12}{:>12}\n", lt, lu, lf)?;
            let ht = humanize_kib(lh.high_total, si);
            let hu = humanize_kib(lh.high_used, si);
            let hf = humanize_kib(lh.high_free, si);
            write!(w, "High:   {:>12}{:>12}{:>12}\n", ht, hu, hf)?;
        }
        let st = humanize_kib(stats.swap_total, si);
        let su = humanize_kib(stats.swap_used, si);
        let sf = humanize_kib(stats.swap_free, si);
        write!(w, "Swap:   {:>12}{:>12}{:>12}\n", st, su, sf)?;
        if let Some(c) = committed {
            let cl = humanize_kib(c.limit, si);
            let cu = humanize_kib(c.committed, si);
            let cf = humanize_kib(c.free, si);
            write!(w, "Comm:   {:>12}{:>12}{:>12}\n", cl, cu, cf)?;
        }
        if show_total {
            let tt = humanize_kib(stats.total.saturating_add(stats.swap_total), si);
            let tu = humanize_kib(stats.used.saturating_add(stats.swap_used), si);
            let tf = humanize_kib(stats.free.saturating_add(stats.swap_free), si);
            write!(w, "Total:  {:>12}{:>12}{:>12}\n", tt, tu, tf)?;
        }
    } else {
        if let Some(wm) = wide {
            write!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n",
                stats.total, stats.used, stats.free, stats.shared, wm.buffers, wm.cache, stats.available
            )?;
        } else {
            write!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n",
                stats.total, stats.used, stats.free, stats.shared, stats.buff_cache, stats.available
            )?;
        }
        if let Some(lh) = lohi {
            write!(w, "Low:    {:>12}{:>12}{:>12}\n", lh.low_total, lh.low_used, lh.low_free)?;
            write!(w, "High:   {:>12}{:>12}{:>12}\n", lh.high_total, lh.high_used, lh.high_free)?;
        }
        write!(
            w,
            "Swap:   {:>12}{:>12}{:>12}\n",
            stats.swap_total, stats.swap_used, stats.swap_free
        )?;
        if let Some(c) = committed {
            write!(w, "Comm:   {:>12}{:>12}{:>12}\n", c.limit, c.committed, c.free)?;
        }
        if show_total {
            if let Some(t) = totals {
                write!(w, "Total:  {:>12}{:>12}{:>12}\n", t.tt, t.tu, t.tf)?;
            } else {
                let tt = stats.total.saturating_add(stats.swap_total);
                let tu = stats.used.saturating_add(stats.swap_used);
                let tf = stats.free.saturating_add(stats.swap_free);
                write!(w, "Total:  {:>12}{:>12}{:>12}\n", tt, tu, tf)?;
            }
        }
    }
    Ok(())
}

pub fn format_free_line_output<W: std::io::Write>(mut w: W, stats: &memory::MemoryStats, human_readable: bool, si: bool) -> std::io::Result<()> {
    if human_readable {
        let swap_use = humanize_kib(stats.swap_used, si);
        let cach_use = humanize_kib(stats.buff_cache, si);
        let mem_use = humanize_kib(stats.used, si);
        let mem_free = humanize_kib(stats.free, si);
        write!(w, "SwapUse {:>11} CachUse {:>11}  MemUse {:>11} MemFree {:>11}\n", swap_use, cach_use, mem_use, mem_free)?;
    } else {
        write!(w, "SwapUse {:>11} CachUse {:>11}  MemUse {:>11} MemFree {:>11}\n", stats.swap_used, stats.buff_cache, stats.used, stats.free)?;
    }
    Ok(())
}