use crate::cli;
use crate::format::{self, Row};
use libproc::procfs::pids::{self, FetchType, PidItem};

pub fn run(cli: &cli::Cli) {
    let self_pid = std::process::id() as i32;
    let self_stat = pids::read_proc_stat(self_pid).unwrap_or_default();
    let self_tty_nr = self_stat.tty_nr;
    let self_tty_name: Option<String> = pids::read_proc_tty_name(self_pid).unwrap_or_default();
    let self_euid: u32 = match pids::read_proc_status(self_pid) {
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

    let items = [
        PidItem::Pid,
        PidItem::Ppid,
        PidItem::TtyNr,
        PidItem::UtimeTicks,
        PidItem::StimeTicks,
        PidItem::StarttimeTicks,
        PidItem::Session,
        PidItem::Comm,
        PidItem::Cmdline,
        PidItem::Euid,
        PidItem::Ruid,
        PidItem::Rgid,
        PidItem::Egid,
    ];
    let mut info = if !cli.quick_pid.is_empty() || cli.q_used_count > 0 {
        pids::pids_new_from_list(&items, &cli.quick_pid)
    } else if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        // Placeholder container; we'll use threads_info below
        pids::pids_new(&items)
    } else {
        pids::pids_new(&items)
    };
    let mut threads_info = if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        Some(pids::threads_new(&items))
    } else {
        None
    };
    let mut rows: Vec<Row> = Vec::new();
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
    let mut available_ttys: Vec<String> = Vec::new();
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
            } else if let Some(n) = libproc::compat::gid_by_name(f) {
                rgid_filters.push(n);
            } else {
                eprintln!("ps: No group named '{}'", f);
                return;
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
            } else if let Some(n) = libproc::compat::gid_by_name(f) {
                egid_filters.push(n);
            } else {
                eprintln!("ps: Invalid process group: {}", f);
                eprintln!("ps: No group named '{}'", f);
                return;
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
            } else if let Some(n) = libproc::compat::uid_by_name(f) {
                euid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return;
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
            } else if let Some(n) = libproc::compat::uid_by_name(f) {
                ruid_filters.push(n);
            } else {
                eprintln!("ps: No user named '{}'", f);
                return;
            }
        }
        ruid_filters.sort_unstable();
        ruid_filters.dedup();
    }
    // Iterate processes or threads depending on H
    loop {
        let maybe = if let Some(ref mut ti) = threads_info {
            pids::threads_get(ti, FetchType::Next)
        } else {
            pids::pids_get(&mut info, FetchType::Next)
        };
        let st = match maybe {
            Some(s) => s,
            None => break,
        };
        let mut on_same_tty = false;
        if self_tty_nr != 0 {
            if let Some(nr) = st.tty_nr {
                on_same_tty = nr == self_tty_nr;
            }
        } else if let Some(ref mytty) = self_tty_name {
            if let Some(ref tty) = st.tty_name {
                on_same_tty = *tty == mytty.clone();
            }
        }
        let has_tty = match (st.tty_nr, &st.tty_name) {
            (Some(nr), _) if nr != 0 => true,
            (_, Some(_)) => true,
            _ => false,
        };

        let quick_mode = !cli.quick_pid.is_empty() || cli.q_used_count > 0;
        let any_selection = if quick_mode {
            true
        } else {
            cli.all_a
                || cli.all_e
                || cli.opt_a
                || cli.opt_d
                || cli.a_positional
                || cli.x_positional
                || cli.t_positional
                || cli.h_threads
                || !cli.by_comm.is_empty()
                || !rgid_filters.is_empty()
                || !egid_filters.is_empty()
                || !euid_filters.is_empty()
                || !ruid_filters.is_empty()
                || !pid_filters.is_empty()
                || !ppid_filters.is_empty()
                || !sid_filters.is_empty()
                || !tty_filters.is_empty()
        };
        let mut keep_union = false;
        if cli.all_a || cli.all_e {
            keep_union = true;
        }
        if cli.opt_a {
            let is_session_leader = match st.session {
                Some(s) => s == st.pid,
                None => false,
            };
            keep_union |= has_tty && !is_session_leader;
        }
        if cli.opt_d {
            let is_session_leader = match st.session {
                Some(s) => s == st.pid,
                None => false,
            };
            keep_union |= !is_session_leader;
        }
        // BSD personality options are additive
        if cli.a_positional && cli.x_positional {
            keep_union = true;
        } else {
            if cli.a_positional {
                keep_union |= has_tty;
            }
            if cli.x_positional {
                keep_union |= st.euid.unwrap_or(u32::MAX) == self_euid;
            }
            if cli.t_positional {
                keep_union |= on_same_tty;
            }
            if cli.h_threads {
                keep_union |= has_tty;
            }
        }
        if !cli.by_comm.is_empty() {
            let mut base_name = st.comm.clone().unwrap_or_else(|| "".to_string());
            if let Some(idx) = base_name.find(" <defunct>") {
                base_name.truncate(idx);
            }
            let name15: String = base_name.chars().take(15).collect();
            let name16: String = base_name.chars().take(16).collect();
            let mut matched = false;
            for f in &cli.by_comm {
                let f15: String = f.chars().take(15).collect();
                let f16: String = f.chars().take(16).collect();
                if base_name == *f
                    || base_name == f15
                    || base_name == f16
                    || name15 == *f
                    || name16 == *f
                {
                    matched = true;
                    break;
                }
            }
            keep_union |= matched;
        }
        if !rgid_filters.is_empty() {
            if let Some(g) = st.rgid {
                if rgid_filters.binary_search(&g).is_ok() {
                    keep_union = true;
                }
            }
        }
        if !egid_filters.is_empty() {
            if let Some(g) = st.egid {
                if egid_filters.binary_search(&g).is_ok() {
                    keep_union = true;
                }
            }
        }
        if !euid_filters.is_empty() {
            if let Some(u) = st.euid {
                if euid_filters.binary_search(&u).is_ok() {
                    keep_union = true;
                }
            }
        }
        if !ruid_filters.is_empty() {
            if let Some(u) = st.ruid {
                if ruid_filters.binary_search(&u).is_ok() {
                    keep_union = true;
                }
            }
        }
        if !pid_filters.is_empty() && pid_filters.binary_search(&st.pid).is_ok() {
            keep_union = true;
        }
        if !ppid_filters.is_empty() {
            if let Some(pp) = st.ppid {
                if ppid_filters.binary_search(&pp).is_ok() {
                    let mut include = true;
                    if cli.ppid_blank_list {
                        let has_two = ppid_filters.binary_search(&2).is_ok();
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
        if !sid_filters.is_empty() {
            if let Some(sid) = st.session {
                if sid_filters.binary_search(&sid).is_ok() {
                    keep_union = true;
                }
            }
            if cli.sid_blank_list {
                let has_two = sid_filters.binary_search(&2).is_ok();
                if has_two && st.pid == 2 {
                    keep_union = true;
                }
            }
        }
        if !tty_filters.is_empty() {
            let tty_disp_now = tty_display(&st.tty_name);
            if tty_disp_now != "?" {
                if tty_filters.binary_search(&tty_disp_now).is_ok() {
                    keep_union = true;
                }
            } else if tty_want_unknown {
                keep_union = true;
            }
        }
        let keep_base = if quick_mode {
            true
        } else if any_selection {
            keep_union
        } else if cli.bsd_long_personality
            || cli.true_command_name
            || cli.env_after_command
            || cli.show_numeric_uid_wchan
            || cli.s_bsd_personality
            || !cli.sort_keys.is_empty()
        {
            has_tty
        } else {
            on_same_tty
        };
        let is_running = match st.stat.as_deref() {
            Some(s) => s.starts_with('R'),
            None => false,
        };
        let after_r = if cli.r_positional && !quick_mode {
            let base_for_r = if !cli.a_positional && !cli.all_a && !cli.all_e {
                on_same_tty
            } else {
                keep_base
            };
            base_for_r && is_running
        } else {
            keep_base
        };
        let after_t = after_r;
        let after_x = after_t;
        let keep = if cli.deselect { !after_x } else { after_x };
        if !keep {
            continue;
        }

        let pid = st.pid;
        let tty = tty_display(&st.tty_name);
        if tty != "?" && available_ttys.binary_search(&tty).is_err() {
            available_ttys.push(tty.clone());
            available_ttys.sort_unstable();
        }
        let time = if cli.bsd_long_personality
            || cli.true_command_name
            || cli.env_after_command
            || cli.show_numeric_uid_wchan
            || cli.s_bsd_personality
            || !cli.sort_keys.is_empty()
        {
            let ut = st.utime_ticks.unwrap_or(0);
            let stt = st.stime_ticks.unwrap_or(0);
            let cut = if cli.cumulative_s {
                st.cutime_ticks.unwrap_or(0)
            } else {
                0
            };
            let cst = if cli.cumulative_s {
                st.cstime_ticks.unwrap_or(0)
            } else {
                0
            };
            let hz = libproc::compat::hz();
            let secs = (((ut
                .saturating_add(stt)
                .saturating_add(cut)
                .saturating_add(cst)) as f64)
                / hz)
                .floor() as u64;
            let mins = secs / 60;
            format!("{}:{:02}", mins, secs % 60)
        } else if cli.opt_long_l {
            if cli.cumulative_s {
                let ut = st.utime_ticks.unwrap_or(0);
                let stt = st.stime_ticks.unwrap_or(0);
                let cut = st.cutime_ticks.unwrap_or(0);
                let cst = st.cstime_ticks.unwrap_or(0);
                libproc::compat::format_cputime_ticks(
                    ut.saturating_add(cut),
                    stt.saturating_add(cst),
                )
            } else {
                st.time_fmt
                    .clone()
                    .unwrap_or_else(|| "00:00:00".to_string())
            }
        } else if cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
            || cli.h_threads
            || cli.s_bsd_personality
        {
            let ut = st.utime_ticks.unwrap_or(0);
            let stt = st.stime_ticks.unwrap_or(0);
            let cut = if cli.cumulative_s {
                st.cutime_ticks.unwrap_or(0)
            } else {
                0
            };
            let cst = if cli.cumulative_s {
                st.cstime_ticks.unwrap_or(0)
            } else {
                0
            };
            let hz = libproc::compat::hz();
            let secs = (((ut
                .saturating_add(stt)
                .saturating_add(cut)
                .saturating_add(cst)) as f64)
                / hz)
                .floor() as u64;
            let mins = secs / 60;
            format!("{}:{:02}", mins, secs % 60)
        } else {
            st.time_fmt
                .clone()
                .unwrap_or_else(|| "00:00:00".to_string())
        };
        let mut c_pcpu: Option<i32> = None;
        if cli.opt_long_l {
            if let (Some(ut), Some(stt), Some(starts)) =
                (st.utime_ticks, st.stime_ticks, st.starttime_ticks)
            {
                if let Some(uptime) = libproc::compat::uptime_secs() {
                    let hz = libproc::compat::hz();
                    let elapsed = uptime - (starts as f64 / hz);
                    if elapsed >= 2.0 {
                        let cpu_secs = (ut.saturating_add(stt) as f64) / hz;
                        let pct = ((cpu_secs / elapsed) * 100.0).round() as i32;
                        let pct = pct.clamp(0, 99);
                        c_pcpu = Some(pct);
                    } else {
                        c_pcpu = Some(0);
                    }
                } else {
                    c_pcpu = Some(0);
                }
            }
        }
        let sz_pages = st
            .vsize_bytes
            .map(|b| (b as usize / libproc::compat::pagesize()) as u64);
        let vsz_kib = st.vsize_bytes.map(|b| b / 1024);
        let rss_kib = match libproc::procfs::pids::read_proc_statm(pid) {
            Ok(s) => {
                let mut parts = s.split_whitespace();
                let _size_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
                let resident_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
                resident_pages.map(|rp| ((rp as usize * libproc::compat::pagesize()) / 1024) as u64)
            }
            Err(_) => None,
        };
        let wchan = st.wchan.clone();
        let state_char = st.state_char;
        let cmd = match st.comm.clone() {
            Some(s) => s,
            None => match st.cmdline.as_ref().and_then(|v| v.first()) {
                Some(s) => s.clone(),
                None => "?".to_string(),
            },
        };
        let unknown_cmd = st.comm.is_none()
            && match st.cmdline.as_ref() {
                Some(v) => v.is_empty(),
                None => true,
            };
        let stat_missing = st.stat.is_none();
        if unknown_cmd && stat_missing {
            continue;
        }
        let mut cmd_full = if (cli.bsd_long_personality
            || cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
            || cli.h_threads
            || cli.env_after_command
            || cli.show_numeric_uid_wchan
            || cli.cumulative_s
            || !cli.sort_keys.is_empty())
            && !cli.true_command_name
        {
            match st.cmdline.as_ref() {
                Some(v) if !v.is_empty() => {
                    let mut c = v.join(" ");
                    if let Some(stat) = st.stat.as_ref() {
                        if stat.starts_with('Z') {
                            c.push_str(" <defunct>");
                        }
                    }
                    Some(c)
                }
                _ => {
                    let mut base = st.comm.clone().unwrap_or_else(|| "?".to_string());
                    if let Some(stat) = st.stat.as_deref() {
                        if let Some(idx) = base.find(" <defunct>") {
                            let name_only = base[..idx].to_string();
                            base = format!("[{}] <defunct>", name_only);
                        } else if stat.starts_with('Z') {
                            base = format!("[{}] <defunct>", base);
                        } else {
                            base = format!("[{}]", base);
                        }
                    } else {
                        base = format!("[{}]", base);
                    }
                    Some(base)
                }
            }
        } else {
            None
        };
        if cli.env_after_command {
            let envs = libproc::procfs::pids::read_proc_environ(pid).unwrap_or_default();
            if !envs.is_empty() {
                let base = cmd_full.clone().unwrap_or_else(|| cmd.clone());
                let env_str = envs.join(" ");
                cmd_full = Some(format!("{} {}", base, env_str));
            } else if cmd_full.is_none() {
                cmd_full = Some(cmd.clone());
            }
        }
        let cls = if cli.opt_long_l && cli.opt_c_sched {
            libproc::compat::sched_class_code(pid)
        } else {
            None
        };
        rows.push(Row {
            pid,
            lwp: st.lwp,
            nlwp: st.nlwp,
            pri: st.pri,
            ni: st.ni,
            cls,
            flags: st.flags,
            state_char,
            uid: st.euid,
            ppid: st.ppid,
            c_pcpu,
            addr: Some("-".to_string()),
            sz_pages,
            vsz_kib,
            rss_kib,
            wchan,
            tty,
            stat: st.stat.clone(),
            time,
            cmd,
            cmd_full,
            is_thread: false,
        });
        if cli.threads_m && threads_info.is_none() {
            if let Ok(tids) = libproc::procfs::pids::list_task_tids(pid) {
                for tid in tids {
                    if let Some(tst) = libproc::procfs::pids::thread_stack_for(pid, tid, &items) {
                        let tty2 = "-".to_string();
                        let time2 = if cli.a_positional
                            || cli.r_positional
                            || cli.t_positional
                            || cli.x_positional
                            || cli.p_blank_list
                            || cli.ppid_blank_list
                            || cli.q_bsd_personality
                            || cli.q_blank_list
                            || cli.sid_blank_list
                            || cli.t_bsd_personality
                            || cli.tty_blank_list
                            || cli.u_bsd_personality
                            || cli.user_blank_list
                            || cli.h_threads
                        {
                            let ut = tst.utime_ticks.unwrap_or(0);
                            let stt = tst.stime_ticks.unwrap_or(0);
                            let hz = libproc::compat::hz();
                            let secs = ((ut.saturating_add(stt) as f64) / hz).floor() as u64;
                            let mins = secs / 60;
                            format!("{}:{:02}", mins, secs % 60)
                        } else {
                            tst.time_fmt
                                .clone()
                                .unwrap_or_else(|| "00:00:00".to_string())
                        };
                        let cmd2 = "-".to_string();
                        let mut cmd_full2 = if (cli.a_positional
                            || cli.r_positional
                            || cli.t_positional
                            || cli.x_positional
                            || cli.p_blank_list
                            || cli.ppid_blank_list
                            || cli.q_bsd_personality
                            || cli.q_blank_list
                            || cli.sid_blank_list
                            || cli.t_bsd_personality
                            || cli.tty_blank_list
                            || cli.u_bsd_personality
                            || cli.user_blank_list
                            || cli.h_threads
                            || cli.env_after_command
                            || !cli.sort_keys.is_empty())
                            && !cli.true_command_name
                        {
                            match tst.cmdline.as_ref() {
                                Some(v) if !v.is_empty() => {
                                    let mut c = v.join(" ");
                                    if let Some(stat) = tst.stat.as_ref() {
                                        if stat.starts_with('Z') {
                                            c.push_str(" <defunct>");
                                        }
                                    }
                                    Some(c)
                                }
                                _ => {
                                    let mut base =
                                        tst.comm.clone().unwrap_or_else(|| "?".to_string());
                                    if let Some(stat) = tst.stat.as_deref() {
                                        if let Some(idx) = base.find(" <defunct>") {
                                            let name_only = base[..idx].to_string();
                                            base = format!("[{}] <defunct>", name_only);
                                        } else if stat.starts_with('Z') {
                                            base = format!("[{}] <defunct>", base);
                                        } else {
                                            base = format!("[{}]", base);
                                        }
                                    } else {
                                        base = format!("[{}]", base);
                                    }
                                    Some(base)
                                }
                            }
                        } else {
                            None
                        };
                        if cli.env_after_command {
                            let envs =
                                libproc::procfs::pids::read_proc_environ(pid).unwrap_or_default();
                            if !envs.is_empty() {
                                let base = cmd_full2.clone().unwrap_or_else(|| cmd2.clone());
                                let env_str = envs.join(" ");
                                cmd_full2 = Some(format!("{} {}", base, env_str));
                            } else if cmd_full2.is_none() {
                                cmd_full2 = Some(cmd2.clone());
                            }
                        }
                        rows.push(Row {
                            pid,
                            lwp: tst.lwp,
                            nlwp: tst.nlwp,
                            pri: tst.pri,
                            ni: tst.ni,
                            cls: None,
                            flags: tst.flags,
                            state_char: tst.state_char,
                            uid: tst.euid,
                            ppid: tst.ppid,
                            c_pcpu: None,
                            addr: Some("-".to_string()),
                            sz_pages: None,
                            vsz_kib: None,
                            rss_kib: None,
                            wchan: None,
                            tty: tty2,
                            stat: tst.stat.clone(),
                            time: time2,
                            cmd: cmd2,
                            cmd_full: cmd_full2,
                            is_thread: true,
                        });
                    }
                }
            }
        }
    }
    if !tty_filters.is_empty() && !cli.t_bsd_personality {
        for f in &tty_filters {
            if f == "?" {
                continue;
            }
            if available_ttys.binary_search(f).is_err() {
                eprintln!("error: TTY could not be found ");
                crate::cli::print_upstream_help_stderr();
                return;
            }
        }
    }
    // Apply sorting if requested
    if !cli.sort_keys.is_empty() {
        apply_sort(&mut rows[..], &cli.sort_keys);
    }
    if cli.opt_long_l {
        if cli.bsd_long_personality {
            if cli.opt_c_sched {
                format::print_bsd_long_c(&rows);
            } else {
                format::print_bsd_long(&rows);
            }
        } else if cli.opt_c_sched {
            format::print_long_c(&rows);
        } else {
            format::print_long(&rows);
        }
    } else if cli.l_threads {
        if cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
        {
            format::print_threads_l(&rows);
        } else {
            format::print_threads_default(&rows);
        }
    } else if cli.threads_t_cap {
        if cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
        {
            format::print_threads_spid(&rows);
        } else {
            format::print_threads_spid_default(&rows);
        }
    } else if cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
        || cli.true_command_name
        || cli.env_after_command
        || cli.show_numeric_uid_wchan
        || cli.s_bsd_personality
        || !cli.sort_keys.is_empty()
    {
        format::print_bsd_a(&rows);
    } else {
        format::print_default(&rows);
    }
}

fn apply_sort(rows: &mut [Row], keys: &[String]) {
    use std::cmp::Ordering;
    let mut specs: Vec<(String, bool)> = Vec::new();
    for k in keys {
        for part in k.split(',') {
            if part.is_empty() {
                continue;
            }
            let (asc, name) = if let Some(rest) = part.strip_prefix('+') {
                (true, rest.to_string())
            } else if let Some(rest) = part.strip_prefix('-') {
                (false, rest.to_string())
            } else {
                (true, part.to_string())
            };
            specs.push((name.to_lowercase(), asc));
        }
    }
    if specs.is_empty() {
        return;
    }
    rows.sort_by(|a, b| {
        for (name, asc) in &specs {
            let ord = match name.as_str() {
                "pid" => a.pid.cmp(&b.pid),
                "ppid" => opt_cmp(&a.ppid, &b.ppid),
                "uid" | "euid" => opt_cmp_u32(&a.uid, &b.uid),
                "pri" | "priority" => opt_cmp_i32(&a.pri, &b.pri),
                "ni" | "nice" => opt_cmp_i32(&a.ni, &b.ni),
                "vsz" => opt_cmp_u64(&a.vsz_kib, &b.vsz_kib),
                "rss" => opt_cmp_u64(&a.rss_kib, &b.rss_kib),
                "wchan" => opt_cmp_str(&a.wchan, &b.wchan),
                "stat" | "state" => opt_cmp_str(&a.stat, &b.stat),
                "tty" => a.tty.cmp(&b.tty),
                "time" => opt_cmp_u64(&time_secs(a), &time_secs(b)),
                "pcpu" => opt_cmp_i32(&a.c_pcpu, &b.c_pcpu),
                "lwp" | "spid" => opt_cmp_i32(&a.lwp, &b.lwp),
                "nlwp" => opt_cmp_i32(&a.nlwp, &b.nlwp),
                "cls" | "class" => opt_cmp_str(&a.cls, &b.cls),
                "comm" => a.cmd.cmp(&b.cmd),
                "cmd" | "command" => {
                    let ac = a.cmd_full.as_deref().unwrap_or(&a.cmd);
                    let bc = b.cmd_full.as_deref().unwrap_or(&b.cmd);
                    ac.cmp(bc)
                }
                _ => Ordering::Equal,
            };
            if ord != Ordering::Equal {
                return if *asc { ord } else { ord.reverse() };
            }
        }
        a.pid.cmp(&b.pid)
    });
}

fn time_secs(r: &Row) -> Option<u64> {
    // Prefer numeric time if available; otherwise attempt parse from string
    parse_time(&r.time)
}

fn parse_time(s: &str) -> Option<u64> {
    // Supported formats: M:SS, HH:MM:SS, D-HH:MM:SS
    let mut days = 0u64;
    let rest = if let Some((d, tail)) = s.split_once('-') {
        days = d.parse::<u64>().ok()?;
        tail
    } else {
        s
    };
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() == 2 {
        let m = parts[0].parse::<u64>().ok()?;
        let sec = parts[1].parse::<u64>().ok()?;
        Some(days * 86_400 + m * 60 + sec)
    } else if parts.len() == 3 {
        let h = parts[0].parse::<u64>().ok()?;
        let m = parts[1].parse::<u64>().ok()?;
        let sec = parts[2].parse::<u64>().ok()?;
        Some(days * 86_400 + h * 3600 + m * 60 + sec)
    } else {
        None
    }
}

fn opt_cmp<T: Ord>(a: &Option<T>, b: &Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(av), Some(bv)) => av.cmp(bv),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}
fn opt_cmp_i32(a: &Option<i32>, b: &Option<i32>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_u32(a: &Option<u32>, b: &Option<u32>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_u64(a: &Option<u64>, b: &Option<u64>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}
fn opt_cmp_str(a: &Option<String>, b: &Option<String>) -> std::cmp::Ordering {
    opt_cmp(a, b)
}

fn tty_display(name: &Option<String>) -> String {
    match name {
        Some(s) => {
            if let Some(rest) = s.strip_prefix("/dev/") {
                rest.to_string()
            } else {
                s.clone()
            }
        }
        None => "?".to_string(),
    }
}
