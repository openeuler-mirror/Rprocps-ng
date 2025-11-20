use crate::cli;
use libproc::PidsStack;

#[derive(Clone, Debug)]
pub struct SelfCtx {
    pub tty_nr: i32,
    pub tty_name: Option<String>,
    pub euid: u32,
}

#[derive(Clone, Debug)]
pub struct Filters {
    pub pid_filters: Vec<i32>,
    pub ppid_filters: Vec<i32>,
    pub sid_filters: Vec<i32>,
    pub tty_filters: Vec<String>,
    pub rgid_filters: Vec<u32>,
    pub egid_filters: Vec<u32>,
    pub euid_filters: Vec<u32>,
    pub ruid_filters: Vec<u32>,
    pub tty_want_unknown: bool,
}

pub fn read_self_ctx() -> SelfCtx {
    let pid = std::process::id() as i32;
    let stat = libproc::read_proc_stat(pid).unwrap_or_default();
    let tty_nr = stat.tty_nr;
    let tty_name: Option<String> = libproc::read_proc_tty_name(pid).unwrap_or_default();
    let euid: u32 = match libproc::read_proc_status(pid) {
        Ok(s) => {
            let mut uid: u32 = 0;
            for line in s.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    let toks: Vec<&str> = rest.split_whitespace().collect();
                    if toks.len() >= 2 {
                        if let Ok(e) = toks[1].parse::<u32>() {
                            uid = e;
                        }
                    }
                    break;
                }
            }
            uid
        }
        Err(_) => 0,
    };
    SelfCtx {
        tty_nr,
        tty_name,
        euid,
    }
}

pub fn build_filters(cli: &cli::Cli) -> Result<Filters, ()> {
    let mut pid_filters: Vec<i32> = Vec::new();
    if !cli.by_pid.is_empty() {
        pid_filters = cli.by_pid.clone();
        pid_filters.sort_unstable();
        pid_filters.dedup();
    }
    let mut ppid_filters: Vec<i32> = Vec::new();
    if !cli.by_ppid.is_empty() {
        ppid_filters = cli.by_ppid.clone();
        ppid_filters.sort_unstable();
        ppid_filters.dedup();
    }
    let mut sid_filters: Vec<i32> = Vec::new();
    if !cli.by_sid.is_empty() {
        sid_filters = cli.by_sid.clone();
        sid_filters.sort_unstable();
        sid_filters.dedup();
    }
    let mut tty_filters: Vec<String> = Vec::new();
    let mut tty_want_unknown = false;
    if !cli.by_tty.is_empty() {
        tty_filters = cli
            .by_tty
            .iter()
            .map(|t| {
                if let Some(rest) = t.strip_prefix("/dev/") {
                    rest.to_string()
                } else {
                    t.clone()
                }
            })
            .collect();
        tty_filters.sort_unstable();
        tty_filters.dedup();
        tty_want_unknown = tty_filters.iter().any(|s| s == "?");
    }
    let mut rgid_filters: Vec<u32> = Vec::new();
    if !cli.by_rgid.is_empty() {
        for f in &cli.by_rgid {
            if let Ok(n) = f.parse::<u32>() {
                rgid_filters.push(n);
            } else if let Some(n) = libproc::gid_by_name(f) {
                rgid_filters.push(n);
            } else {
                eprintln!("ps: No group named '{}'", f);
                return Err(());
            }
        }
        rgid_filters.sort_unstable();
        rgid_filters.dedup();
    }
    let mut egid_filters: Vec<u32> = Vec::new();
    if !cli.by_group.is_empty() {
        for f in &cli.by_group {
            if let Ok(n) = f.parse::<u32>() {
                egid_filters.push(n);
            } else if let Some(n) = libproc::gid_by_name(f) {
                egid_filters.push(n);
            } else {
                eprintln!("ps: Invalid process group: {}", f);
                eprintln!("ps: No group named '{}'", f);
                return Err(());
            }
        }
        egid_filters.sort_unstable();
        egid_filters.dedup();
    }
    let mut euid_filters: Vec<u32> = Vec::new();
    if !cli.by_euid.is_empty() {
        for f in &cli.by_euid {
            if let Ok(n) = f.parse::<u32>() {
                euid_filters.push(n);
            } else if let Some(n) = libproc::uid_by_name(f) {
                euid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return Err(());
            }
        }
        euid_filters.sort_unstable();
        euid_filters.dedup();
    }
    let mut ruid_filters: Vec<u32> = Vec::new();
    if !cli.by_ruid.is_empty() {
        for f in &cli.by_ruid {
            if let Ok(n) = f.parse::<u32>() {
                ruid_filters.push(n);
            } else if let Some(n) = libproc::uid_by_name(f) {
                ruid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return Err(());
            }
        }
        ruid_filters.sort_unstable();
        ruid_filters.dedup();
    }
    Ok(Filters {
        pid_filters,
        ppid_filters,
        sid_filters,
        tty_filters,
        rgid_filters,
        egid_filters,
        euid_filters,
        ruid_filters,
        tty_want_unknown,
    })
}

pub fn quick_mode(cli: &cli::Cli) -> bool {
    !cli.quick_pid.is_empty() || cli.q_used_count > 0
}

pub fn any_selection(cli: &cli::Cli, f: &Filters) -> bool {
    cli.all_a
        || cli.all_e
        || cli.opt_a
        || cli.opt_d
        || cli.a_positional
        || cli.x_positional
        || cli.t_positional
        || cli.h_threads
        || !cli.by_comm.is_empty()
        || !f.rgid_filters.is_empty()
        || !f.egid_filters.is_empty()
        || !f.euid_filters.is_empty()
        || !f.ruid_filters.is_empty()
        || !f.pid_filters.is_empty()
        || !f.ppid_filters.is_empty()
        || !f.sid_filters.is_empty()
        || !f.tty_filters.is_empty()
}

fn on_same_tty(sc: &SelfCtx, st: &PidsStack) -> bool {
    let mut same = false;
    if sc.tty_nr != 0 {
        if let Some(nr) = st.tty_nr {
            same = nr == sc.tty_nr;
        }
    } else if let Some(ref mytty) = sc.tty_name {
        if let Some(ref tty) = st.tty_name {
            same = *tty == mytty.clone();
        }
    }
    same
}

fn has_tty(st: &PidsStack) -> bool {
    match (st.tty_nr, &st.tty_name) {
        (Some(nr), _) if nr != 0 => true,
        (_, Some(_)) => true,
        _ => false,
    }
}

fn match_name(cli: &cli::Cli, st: &PidsStack) -> bool {
    if cli.by_comm.is_empty() {
        return false;
    }
    let mut base_name = st.comm.clone().unwrap_or_default();
    if let Some(idx) = base_name.find(" <defunct>") {
        base_name.truncate(idx);
    }
    let name15: String = base_name.chars().take(15).collect();
    let name16: String = base_name.chars().take(16).collect();
    for f in &cli.by_comm {
        let f15: String = f.chars().take(15).collect();
        let f16: String = f.chars().take(16).collect();
        if base_name == *f || base_name == f15 || base_name == f16 || name15 == *f || name16 == *f {
            return true;
        }
    }
    false
}

pub fn keep_by_filters(
    cli: &cli::Cli,
    st: &PidsStack,
    sc: &SelfCtx,
    f: &Filters,
    quick: bool,
    any_sel: bool,
) -> bool {
    let on_tty = on_same_tty(sc, st);
    let has = has_tty(st);
    let mut keep_union = false;
    if cli.all_a || cli.all_e {
        keep_union = true;
    }
    if cli.opt_a {
        let is_session_leader = match st.session {
            Some(s) => s == st.pid,
            None => false,
        };
        keep_union |= has && !is_session_leader;
    }
    if cli.opt_d {
        let is_session_leader = match st.session {
            Some(s) => s == st.pid,
            None => false,
        };
        keep_union |= !is_session_leader;
    }
    if cli.a_positional && cli.x_positional {
        keep_union = true;
    } else {
        if cli.a_positional {
            keep_union |= has;
        }
        if cli.x_positional {
            keep_union |= st.euid.unwrap_or(u32::MAX) == sc.euid;
        }
        if cli.t_positional {
            keep_union |= on_tty;
        }
        if cli.h_threads {
            keep_union |= has;
        }
    }
    if match_name(cli, st) {
        keep_union = true;
    }
    if !f.rgid_filters.is_empty() {
        if let Some(g) = st.rgid {
            if f.rgid_filters.binary_search(&g).is_ok() {
                keep_union = true;
            }
        }
    }
    if !f.egid_filters.is_empty() {
        if let Some(g) = st.egid {
            if f.egid_filters.binary_search(&g).is_ok() {
                keep_union = true;
            }
        }
    }
    if !f.euid_filters.is_empty() {
        if let Some(u) = st.euid {
            if f.euid_filters.binary_search(&u).is_ok() {
                keep_union = true;
            }
        }
    }
    if !f.ruid_filters.is_empty() {
        if let Some(u) = st.ruid {
            if f.ruid_filters.binary_search(&u).is_ok() {
                keep_union = true;
            }
        }
    }
    if !f.pid_filters.is_empty() && f.pid_filters.binary_search(&st.pid).is_ok() {
        keep_union = true;
    }
    if !f.ppid_filters.is_empty() {
        if let Some(pp) = st.ppid {
            if f.ppid_filters.binary_search(&pp).is_ok() {
                let mut include = true;
                if cli.ppid_blank_list {
                    let has_two = f.ppid_filters.binary_search(&2).is_ok();
                    if has_two && pp == 2 {
                        let is_kernel = st.cmdline.as_ref().is_none_or(|v| v.is_empty());
                        if is_kernel && st.pid != 2 {
                            include = false;
                        }
                    }
                }
                if include {
                    keep_union = true;
                }
            }
        }
    }
    if !f.sid_filters.is_empty() {
        if let Some(sid) = st.session {
            if f.sid_filters.binary_search(&sid).is_ok() {
                keep_union = true;
            }
        }
        if cli.sid_blank_list {
            let has_two = f.sid_filters.binary_search(&2).is_ok();
            if has_two && st.pid == 2 {
                keep_union = true;
            }
        }
    }
    if !f.tty_filters.is_empty() {
        if let Some(ref name) = st.tty_name {
            let tty_disp_now = if let Some(rest) = name.strip_prefix("/dev/") {
                rest.to_string()
            } else {
                name.clone()
            };
            if tty_disp_now != "?" {
                if f.tty_filters.binary_search(&tty_disp_now).is_ok() {
                    keep_union = true;
                }
            } else if f.tty_want_unknown {
                keep_union = true;
            }
        } else if f.tty_want_unknown {
            keep_union = true;
        }
    }
    let keep_base = if quick {
        true
    } else if any_sel {
        keep_union
    } else if cli.bsd_long_personality
        || cli.true_command_name
        || cli.env_after_command
        || cli.show_numeric_uid_wchan
        || cli.s_bsd_personality
        || !cli.sort_keys.is_empty()
    {
        has
    } else {
        on_tty
    };
    let is_running = match st.stat.as_deref() {
        Some(s) => s.starts_with('R'),
        None => false,
    };
    let after_r = if cli.r_positional && !quick {
        let base_for_r = if !cli.a_positional && !cli.all_a && !cli.all_e {
            on_tty
        } else {
            keep_base
        };
        base_for_r && is_running
    } else {
        keep_base
    };
    if cli.deselect {
        !after_r
    } else {
        after_r
    }
}

pub fn verify_tty_filters(
    cli: &cli::Cli,
    f: &Filters,
    available_ttys: &[String],
) -> Result<(), ()> {
    if !f.tty_filters.is_empty() && !cli.t_bsd_personality {
        for t in &f.tty_filters {
            if t == "?" {
                continue;
            }
            if available_ttys.binary_search(t).is_err() {
                eprintln!("error: TTY could not be found ");
                crate::cli::print_upstream_help_stderr();
                return Err(());
            }
        }
    }
    Ok(())
}
