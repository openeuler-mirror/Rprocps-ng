use libproc::sysinfo::memory;

pub struct FormatOptions<'a> {
    pub human_readable: bool,
    pub si: bool,
    pub lohi: Option<&'a LowHigh>,
    pub show_total: bool,
    pub committed: Option<&'a CommitStats>,
    pub wide: Option<&'a WideMem>,
    pub totals: Option<&'a Totals>,
}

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
    if v_kib == 0 {
        return "0B".to_string();
    }
    let bytes = v_kib.saturating_mul(1024);
    if si {
        const K: f64 = 1_000.0;
        const M: f64 = 1_000_000.0;
        const G: f64 = 1_000_000_000.0;
        const T: f64 = 1_000_000_000_000.0;
        const P: f64 = 1_000_000_000_000_000.0;
        let b = bytes as f64;
        if b >= P {
            let v = b / P;
            return if v < 10.0 {
                format!("{:.1}P", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}P", v.floor())
            };
        }
        if b >= T {
            let v = b / T;
            return if v < 10.0 {
                format!("{:.1}T", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}T", v.floor())
            };
        }
        if b >= G {
            let v = b / G;
            return if v < 10.0 {
                format!("{:.1}G", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}G", v.floor())
            };
        }
        if b >= M {
            let v = b / M;
            return if v < 10.0 {
                format!("{:.1}M", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}M", v.floor())
            };
        }
        let v = b / K;
        if v < 10.0 {
            format!("{:.1}K", (v * 10.0).round() / 10.0)
        } else {
            format!("{:.0}K", v.floor())
        }
    } else {
        const K: f64 = 1024.0;
        const M: f64 = 1024.0 * 1024.0;
        const G: f64 = 1024.0 * 1024.0 * 1024.0;
        const T: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
        const P: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0;
        let b = bytes as f64;
        if b >= P {
            let v = b / P;
            return if v < 10.0 {
                format!("{:.1}Pi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Pi", v.floor())
            };
        }
        if b >= T {
            let v = b / T;
            return if v < 10.0 {
                format!("{:.1}Ti", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Ti", v.floor())
            };
        }
        if b >= G {
            let v = b / G;
            return if v < 10.0 {
                format!("{:.1}Gi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Gi", v.floor())
            };
        }
        if b >= M {
            let v = b / M;
            return if v < 10.0 {
                format!("{:.1}Mi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Mi", v.floor())
            };
        }
        let v = b / K;
        if v < 10.0 {
            format!("{:.1}Ki", (v * 10.0).round() / 10.0)
        } else {
            format!("{:.0}Ki", v.floor())
        }
    }
}

pub fn format_free_output<W: std::io::Write>(
    mut w: W,
    stats: &memory::MemoryStats,
    opts: &FormatOptions,
) -> std::io::Result<()> {
    if opts.wide.is_some() {
        writeln!(w, "               total        used        free      shared     buffers       cache   available")?;
    } else {
        writeln!(
            w,
            "               total        used        free      shared  buff/cache   available"
        )?;
    }
    if opts.human_readable {
        let t = humanize_kib(stats.total, opts.si);
        let u = humanize_kib(stats.used, opts.si);
        let f = humanize_kib(stats.free, opts.si);
        let s = humanize_kib(stats.shared, opts.si);
        let b = match opts.wide {
            Some(wm) => humanize_kib(wm.buffers, opts.si),
            None => humanize_kib(stats.buff_cache, opts.si),
        };
        let c = match opts.wide {
            Some(wm) => humanize_kib(wm.cache, opts.si),
            None => String::new(),
        };
        let a = humanize_kib(stats.available, opts.si);
        if opts.wide.is_some() {
            writeln!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}{:>12}",
                t, u, f, s, b, c, a
            )?;
        } else {
            writeln!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}",
                t, u, f, s, b, a
            )?;
        }
        if let Some(lh) = opts.lohi {
            let lt = humanize_kib(lh.low_total, opts.si);
            let lu = humanize_kib(lh.low_used, opts.si);
            let lf = humanize_kib(lh.low_free, opts.si);
            writeln!(w, "Low:    {:>12}{:>12}{:>12}", lt, lu, lf)?;
            let ht = humanize_kib(lh.high_total, opts.si);
            let hu = humanize_kib(lh.high_used, opts.si);
            let hf = humanize_kib(lh.high_free, opts.si);
            writeln!(w, "High:   {:>12}{:>12}{:>12}", ht, hu, hf)?;
        }
        let st = humanize_kib(stats.swap_total, opts.si);
        let su = humanize_kib(stats.swap_used, opts.si);
        let sf = humanize_kib(stats.swap_free, opts.si);
        writeln!(w, "Swap:   {:>12}{:>12}{:>12}", st, su, sf)?;
        if let Some(c) = opts.committed {
            let cl = humanize_kib(c.limit, opts.si);
            let cu = humanize_kib(c.committed, opts.si);
            let cf = humanize_kib(c.free, opts.si);
            writeln!(w, "Comm:   {:>12}{:>12}{:>12}", cl, cu, cf)?;
        }
        if opts.show_total {
            let tt = humanize_kib(stats.total.saturating_add(stats.swap_total), opts.si);
            let tu = humanize_kib(stats.used.saturating_add(stats.swap_used), opts.si);
            let tf = humanize_kib(stats.free.saturating_add(stats.swap_free), opts.si);
            writeln!(w, "Total:  {:>12}{:>12}{:>12}", tt, tu, tf)?;
        }
    } else {
        if let Some(wm) = opts.wide {
            writeln!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}{:>12}",
                stats.total,
                stats.used,
                stats.free,
                stats.shared,
                wm.buffers,
                wm.cache,
                stats.available
            )?;
        } else {
            writeln!(
                w,
                "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}",
                stats.total,
                stats.used,
                stats.free,
                stats.shared,
                stats.buff_cache,
                stats.available
            )?;
        }
        if let Some(lh) = opts.lohi {
            writeln!(
                w,
                "Low:    {:>12}{:>12}{:>12}",
                lh.low_total, lh.low_used, lh.low_free
            )?;
            writeln!(
                w,
                "High:   {:>12}{:>12}{:>12}",
                lh.high_total, lh.high_used, lh.high_free
            )?;
        }
        writeln!(
            w,
            "Swap:   {:>12}{:>12}{:>12}",
            stats.swap_total, stats.swap_used, stats.swap_free
        )?;
        if let Some(c) = opts.committed {
            writeln!(
                w,
                "Comm:   {:>12}{:>12}{:>12}",
                c.limit, c.committed, c.free
            )?;
        }
        if opts.show_total {
            if let Some(t) = opts.totals {
                writeln!(w, "Total:  {:>12}{:>12}{:>12}", t.tt, t.tu, t.tf)?;
            } else {
                let tt = stats.total.saturating_add(stats.swap_total);
                let tu = stats.used.saturating_add(stats.swap_used);
                let tf = stats.free.saturating_add(stats.swap_free);
                writeln!(w, "Total:  {:>12}{:>12}{:>12}", tt, tu, tf)?;
            }
        }
    }
    Ok(())
}

pub fn format_free_line_output<W: std::io::Write>(
    mut w: W,
    stats: &memory::MemoryStats,
    human_readable: bool,
    si: bool,
) -> std::io::Result<()> {
    if human_readable {
        let swap_use = humanize_kib(stats.swap_used, si);
        let cach_use = humanize_kib(stats.buff_cache, si);
        let mem_use = humanize_kib(stats.used, si);
        let mem_free = humanize_kib(stats.free, si);
        writeln!(
            w,
            "SwapUse {:>11} CachUse {:>11}  MemUse {:>11} MemFree {:>11}",
            swap_use, cach_use, mem_use, mem_free
        )?;
    } else {
        writeln!(
            w,
            "SwapUse {:>11} CachUse {:>11}  MemUse {:>11} MemFree {:>11}",
            stats.swap_used, stats.buff_cache, stats.used, stats.free
        )?;
    }
    Ok(())
}
