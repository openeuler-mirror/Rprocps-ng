use crate::cli;
use crate::format::Row;
use crate::selection::{keep_by_filters, Filters, SelfCtx};
use crate::util::{tty_display, update_available_ttys};
use libproc::{FetchType, PidItem, PidsInfo, PidsStack, ThreadsInfo};

pub struct RunCtx<'a> {
    pub cli: &'a cli::Cli,
    pub self_ctx: SelfCtx,
    pub filters: Filters,
    pub available_ttys: Vec<String>,
    pub rows: Vec<Row>,
    pub threads_iterating: bool,
    pub items: Vec<PidItem>,
    pub quick: bool,
    pub any_sel: bool,
}

impl<'a> RunCtx<'a> {
    pub fn new(
        cli: &'a cli::Cli,
        self_ctx: SelfCtx,
        filters: Filters,
        items: &[PidItem],
        threads_iterating: bool,
        quick: bool,
        any_sel: bool,
    ) -> Self {
        Self {
            cli,
            self_ctx,
            filters,
            available_ttys: Vec::new(),
            rows: Vec::new(),
            threads_iterating,
            items: items.to_vec(),
            quick,
            any_sel,
        }
    }
}

pub fn resolve_cmd(st: &PidsStack) -> String {
    match st.comm.clone() {
        Some(s) => s,
        None => match st.cmdline.as_ref().and_then(|v| v.first()) {
            Some(s) => s.clone(),
            None => "?".to_string(),
        },
    }
}

pub fn resolve_cmd_full(cli: &cli::Cli, st: &PidsStack, cmd: &str) -> Option<String> {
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
        let envs = libproc::read_proc_environ(st.pid).unwrap_or_default();
        if !envs.is_empty() {
            let base = cmd_full.clone().unwrap_or_else(|| cmd.to_string());
            let env_str = envs.join(" ");
            cmd_full = Some(format!("{} {}", base, env_str));
        } else if cmd_full.is_none() {
            cmd_full = Some(cmd.to_string());
        }
    }
    cmd_full
}

pub fn compute_time(cli: &cli::Cli, st: &PidsStack) -> String {
    if cli.bsd_long_personality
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
        let hz = libproc::hz();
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
            libproc::format_cputime_ticks(ut.saturating_add(cut), stt.saturating_add(cst))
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
        let hz = libproc::hz();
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
    }
}

pub fn compute_pcpu(cli: &cli::Cli, st: &PidsStack) -> Option<i32> {
    if !cli.opt_long_l {
        return None;
    }
    if let (Some(ut), Some(stt), Some(starts)) =
        (st.utime_ticks, st.stime_ticks, st.starttime_ticks)
    {
        if let Some(uptime) = libproc::uptime_secs() {
            let hz = libproc::hz();
            let elapsed = uptime - (starts as f64 / hz);
            if elapsed >= 2.0 {
                let cpu_secs = (ut.saturating_add(stt) as f64) / hz;
                let pct = ((cpu_secs / elapsed) * 100.0).round() as i32;
                return Some(pct.clamp(0, 99));
            } else {
                return Some(0);
            }
        } else {
            return Some(0);
        }
    }
    None
}

pub fn compute_thread_time(cli: &cli::Cli, tst: &PidsStack) -> String {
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
        || cli.h_threads
    {
        let ut = tst.utime_ticks.unwrap_or(0);
        let stt = tst.stime_ticks.unwrap_or(0);
        let hz = libproc::hz();
        let secs = ((ut.saturating_add(stt) as f64) / hz).floor() as u64;
        let mins = secs / 60;
        format!("{}:{:02}", mins, secs % 60)
    } else {
        tst.time_fmt
            .clone()
            .unwrap_or_else(|| "00:00:00".to_string())
    }
}

pub fn build_row(cli: &cli::Cli, st: &PidsStack) -> Row {
    let pid = st.pid;
    let time = compute_time(cli, st);
    let c_pcpu = compute_pcpu(cli, st);
    let sz_pages = st
        .vsize_bytes
        .map(|b| (b as usize / libproc::pagesize()) as u64);
    let vsz_kib = st.vsize_bytes.map(|b| b / 1024);
    let rss_kib = match libproc::read_proc_statm(pid) {
        Ok(s) => {
            let mut parts = s.split_whitespace();
            let _size_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
            let resident_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
            resident_pages.map(|rp| ((rp as usize * libproc::pagesize()) / 1024) as u64)
        }
        Err(_) => None,
    };
    let wchan = st.wchan.clone();
    let state_char = st.state_char;
    let cmd = resolve_cmd(st);
    let cmd_full = resolve_cmd_full(cli, st, &cmd);
    let cls = if cli.opt_long_l && cli.opt_c_sched {
        libproc::sched_class_code(pid)
    } else {
        None
    };
    Row {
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
        tty: tty_display(&st.tty_name),
        stat: st.stat.clone(),
        time,
        cmd,
        cmd_full,
        is_thread: false,
    }
}

pub fn build_thread_row(cli: &cli::Cli, pid: i32, tst: &PidsStack) -> Row {
    let time = compute_thread_time(cli, tst);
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
                let mut base = tst.comm.clone().unwrap_or_else(|| "?".to_string());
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
        let envs = libproc::read_proc_environ(pid).unwrap_or_default();
        if !envs.is_empty() {
            let base = cmd_full2.clone().unwrap_or_else(|| cmd2.clone());
            let env_str = envs.join(" ");
            cmd_full2 = Some(format!("{} {}", base, env_str));
        } else if cmd_full2.is_none() {
            cmd_full2 = Some(cmd2.clone());
        }
    }
    Row {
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
        tty: "-".to_string(),
        stat: tst.stat.clone(),
        time,
        cmd: cmd2,
        cmd_full: cmd_full2,
        is_thread: true,
    }
}

pub fn push_thread_rows_for_pid(ctx: &mut RunCtx, pid: i32) {
    if !ctx.cli.threads_m {
        return;
    }
    if let Ok(tids) = libproc::list_task_tids(pid) {
        for tid in tids {
            if let Some(tst) = libproc::thread_stack_for(pid, tid, &ctx.items) {
                let row = build_thread_row(ctx.cli, pid, &tst);
                ctx.rows.push(row);
            }
        }
    }
}

pub fn should_skip_entry(st: &PidsStack) -> bool {
    let unknown_cmd = st.comm.is_none()
        && match st.cmdline.as_ref() {
            Some(v) => v.is_empty(),
            None => true,
        };
    let stat_missing = st.stat.is_none();
    unknown_cmd && stat_missing
}

pub fn dispatch_print(cli: &cli::Cli, rows: &[Row]) {
    let fmt = if cli.opt_long_l {
        if cli.bsd_long_personality {
            if cli.opt_c_sched {
                crate::format::PsFormat::BsdLongC
            } else {
                crate::format::PsFormat::BsdLong
            }
        } else if cli.opt_c_sched {
            crate::format::PsFormat::SysvLongC
        } else {
            crate::format::PsFormat::SysvLong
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
            crate::format::PsFormat::ThreadsL
        } else {
            crate::format::PsFormat::ThreadsDefault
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
            crate::format::PsFormat::ThreadsSpid
        } else {
            crate::format::PsFormat::ThreadsSpidDefault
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
        crate::format::PsFormat::BsdShort
    } else {
        crate::format::PsFormat::Default
    };

    crate::format::render(fmt, rows);
}

pub fn next_stack(
    info: &mut PidsInfo,
    threads_info: &mut Option<ThreadsInfo>,
) -> Option<PidsStack> {
    if let Some(ref mut ti) = threads_info {
        libproc::threads_get(ti, FetchType::Next)
    } else {
        libproc::pids_get(info, FetchType::Next)
    }
}

pub fn collect_rows_for_stack(ctx: &mut RunCtx, st: PidsStack) {
    if !keep_by_filters(
        ctx.cli,
        &st,
        &ctx.self_ctx,
        &ctx.filters,
        ctx.quick,
        ctx.any_sel,
    ) {
        return;
    }
    let tty = tty_display(&st.tty_name);
    update_available_ttys(&tty, &mut ctx.available_ttys);
    if should_skip_entry(&st) {
        return;
    }
    let row = build_row(ctx.cli, &st);
    ctx.rows.push(row);
    if !ctx.threads_iterating {
        push_thread_rows_for_pid(ctx, st.pid);
    }
}
