use crate::cli;
use crate::format;
use crate::units;
use libproc::procfs::meminfo;
use libproc::sysinfo::memory;
use std::io::Write;

pub fn run(cli: &cli::Cli) {
    if let Some(s) = cli.refresh_interval {
        if s > 0.0 {
            let mut buf = Vec::with_capacity(256);
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            match cli.count {
                Some(n_i64) => {
                    let n = n_i64 as u64;
                    for i in 0..n {
                        render_once_to(&mut buf, cli);
                        let _ = out.write_all(&buf);
                        let _ = out.flush();
                        if i + 1 < n {
                            if !cli.line {
                                let _ = writeln!(out);
                            }
                            std::thread::sleep(std::time::Duration::from_secs_f64(s));
                        }
                    }
                }
                None => loop {
                    render_once_to(&mut buf, cli);
                    let _ = out.write_all(&buf);
                    let _ = out.flush();
                    if !cli.line {
                        let _ = writeln!(out);
                    }
                    std::thread::sleep(std::time::Duration::from_secs_f64(s));
                },
            }
            return;
        }
    }
    if let Some(n_i64) = cli.count {
        if n_i64 > 1 {
            let mut buf = Vec::with_capacity(256);
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            let n = n_i64 as u64;
            for i in 0..n {
                render_once_to(&mut buf, cli);
                let _ = out.write_all(&buf);
                let _ = out.flush();
                if i + 1 < n {
                    if !cli.line {
                        let _ = writeln!(out);
                    }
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

fn build_stats(cli: &cli::Cli) -> Option<(memory::MemoryStats, meminfo::MemInfo)> {
    let mi = match meminfo::read_meminfo() {
        Ok(m) => m,
        Err(_) => {
            return None;
        }
    };
    let mut stats = memory::compute_memory_stats(&mi);
    if !cli.human_readable {
        let unit = units::selected_unit(cli);
        units::apply_unit(&mut stats, unit);
    }
    Some((stats, mi))
}

fn render_once<W: std::io::Write>(mut w: W, cli: &cli::Cli) {
    if let Some((stats, mi)) = build_stats(cli) {
        if cli.line {
            let _ = format::format_free_line_output(&mut w, &stats, cli.human_readable, cli.si);
        } else {
            let mut lohi: Option<format::LowHigh> = None;
            let mut committed: Option<format::CommitStats> = None;
            let mut wide: Option<format::WideMem> = None;
            let mut totals: Option<format::Totals> = None;
            if cli.lohi {
                let lt_k = if mi.low_total > 0 {
                    mi.low_total
                } else if mi.high_total > 0 {
                    mi.mem_total.saturating_sub(mi.high_total)
                } else {
                    mi.mem_total
                };
                let lf_k = if mi.low_free > 0 {
                    mi.low_free
                } else if mi.high_free > 0 {
                    mi.mem_free.saturating_sub(mi.high_free)
                } else {
                    mi.mem_free
                };
                let ht_k = mi.high_total;
                let hf_k = mi.high_free;
                let lu_k = lt_k.saturating_sub(lf_k);
                let hu_k = ht_k.saturating_sub(hf_k);
                if !cli.human_readable {
                    let unit = units::selected_unit(cli);
                    let lt = units::scale_value_kib(lt_k, unit.clone());
                    let lf = units::scale_value_kib(lf_k, unit.clone());
                    let lu = units::scale_value_kib(lu_k, unit.clone());
                    let ht = units::scale_value_kib(ht_k, unit.clone());
                    let hf = units::scale_value_kib(hf_k, unit.clone());
                    let hu = units::scale_value_kib(hu_k, unit);
                    lohi = Some(format::LowHigh {
                        low_total: lt,
                        low_used: lu,
                        low_free: lf,
                        high_total: ht,
                        high_used: hu,
                        high_free: hf,
                    });
                } else {
                    lohi = Some(format::LowHigh {
                        low_total: lt_k,
                        low_used: lu_k,
                        low_free: lf_k,
                        high_total: ht_k,
                        high_used: hu_k,
                        high_free: hf_k,
                    });
                }
            }
            if cli.wide {
                let mut buffers = mi.buffers;
                let mut cache = mi.cached.saturating_add(mi.sreclaimable);
                if !cli.human_readable {
                    let unit = units::selected_unit(cli);
                    buffers = units::scale_value_kib(buffers, unit.clone());
                    cache = units::scale_value_kib(cache, unit.clone());
                }
                wide = Some(format::WideMem { buffers, cache });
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
                committed = Some(format::CommitStats {
                    limit,
                    committed: used,
                    free,
                });
            }
            if cli.total && !cli.human_readable {
                let unit = units::selected_unit(cli);
                let mem_used = if mi.mem_available > 0 {
                    mi.mem_total.saturating_sub(mi.mem_available)
                } else {
                    mi.mem_total.saturating_sub(mi.mem_free).saturating_sub(
                        mi.buffers
                            .saturating_add(mi.cached)
                            .saturating_add(mi.sreclaimable),
                    )
                };
                let swap_used = mi.swap_total.saturating_sub(mi.swap_free);
                let tt = units::scale_value_kib(
                    mi.mem_total.saturating_add(mi.swap_total),
                    unit.clone(),
                );
                let tu = units::scale_value_kib(mem_used.saturating_add(swap_used), unit.clone());
                let tf =
                    units::scale_value_kib(mi.mem_free.saturating_add(mi.swap_free), unit.clone());
                totals = Some(format::Totals { tt, tu, tf });
            }
            let opts = format::FormatOptions {
                human_readable: cli.human_readable,
                si: cli.si,
                lohi: lohi.as_ref(),
                show_total: cli.total,
                committed: committed.as_ref(),
                wide: wide.as_ref(),
                totals: totals.as_ref(),
            };
            let _ = format::format_free_output(&mut w, &stats, &opts);
        }
    }
}

fn render_once_to(buf: &mut Vec<u8>, cli: &cli::Cli) {
    buf.clear();
    let mut cursor = std::io::Cursor::new(buf);
    render_once(&mut cursor, cli);
}
