//! 运行器：连接 CLI、选择器与流水线并驱动一次渲染
//!
//! 职责：
//! - 构建 libproc 采集项与迭代器（进程或线程）
//! - 从 CLI 派生过滤器与运行时上下文，迭代堆栈收集 `Row`
//! - 应用排序并根据开关选择渲染格式，保持与上游一致
//!
//! 兼容性：错误路径与 quick/线程人格位逻辑复刻 procps-ng；输出经 `format` 层统一处理。

use crate::parser;
use crate::display::{dispatch_print, Row};
use crate::select::{
    any_selection, build_filters, quick_mode, read_self_ctx, verify_tty_filters,
};
use crate::sortformat::apply_sort;
use crate::global;
use crate::tty_util::{tty_display, update_available_ttys};
use libproc::{FetchType, PidsInfo, PidsStack, ThreadsInfo, PidItem};

pub struct RunCtx<'a> {
    pub cli: &'a parser::Cli,
    pub self_ctx: crate::select::SelfCtx,
    pub filters: crate::select::Filters,
    pub available_ttys: Vec<String>,
    pub rows: Vec<Row>,
    pub threads_iterating: bool,
    pub items: Vec<PidItem>,
    pub quick: bool,
    pub any_sel: bool,
}

impl<'a> RunCtx<'a> {
    pub fn new(
        cli: &'a parser::Cli,
        self_ctx: crate::select::SelfCtx,
        filters: crate::select::Filters,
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

fn resolve_cmd(st: &PidsStack) -> String {
    match st.comm.clone() {
        Some(s) => s,
        None => match st.cmdline.as_ref().and_then(|v| v.first()) {
            Some(s) => s.clone(),
            None => "?".to_string(),
        },
    }
}

fn resolve_cmd_full(cli: &parser::Cli, st: &PidsStack, cmd: &str) -> Option<String> {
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
                    if stat.starts_with('Z') { c.push_str(" <defunct>"); }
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

fn compute_time(cli: &parser::Cli, st: &PidsStack) -> String {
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
        || cli.s_bsd_personality
    {
        let ut = st.utime_ticks.unwrap_or(0);
        let stt = st.stime_ticks.unwrap_or(0);
        let cut = if cli.cumulative_s { st.cutime_ticks.unwrap_or(0) } else { 0 };
        let cst = if cli.cumulative_s { st.cstime_ticks.unwrap_or(0) } else { 0 };
        let hz = libproc::hz();
        let secs = (((ut.saturating_add(stt).saturating_add(cut).saturating_add(cst)) as f64) / hz).floor() as u64;
        let mins = secs / 60;
        format!("{}:{:02}", mins, secs % 60)
    } else {
        st.time_fmt.clone().unwrap_or_else(|| "00:00:00".to_string())
    }
}

fn compute_pcpu(cli: &parser::Cli, st: &PidsStack) -> Option<i32> {
    if !cli.opt_long_l { return None; }
    if let (Some(ut), Some(stt), Some(starts)) = (st.utime_ticks, st.stime_ticks, st.starttime_ticks) {
        if let Some(uptime) = libproc::uptime_secs() {
            let hz = libproc::hz();
            let elapsed = uptime - (starts as f64 / hz);
            if elapsed >= 2.0 {
                let cpu_secs = (ut.saturating_add(stt) as f64) / hz;
                let pct = ((cpu_secs / elapsed) * 100.0).round() as i32;
                return Some(pct.clamp(0, 99));
            } else { return Some(0); }
        } else { return Some(0); }
    }
    None
}

fn compute_thread_time(cli: &parser::Cli, tst: &PidsStack) -> String {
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
        tst.time_fmt.clone().unwrap_or_else(|| "00:00:00".to_string())
    }
}

fn build_row(cli: &parser::Cli, st: &PidsStack) -> Row {
    let pid = st.pid;
    let time = compute_time(cli, st);
    let c_pcpu = compute_pcpu(cli, st);
    let sz_pages = st.vsize_bytes.map(|b| (b as usize / libproc::pagesize()) as u64);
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
    let cls = if cli.opt_long_l && cli.opt_c_sched { libproc::sched_class_code(pid) } else { None };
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

fn build_thread_row(cli: &parser::Cli, pid: i32, tst: &PidsStack) -> Row {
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
                if let Some(stat) = tst.stat.as_ref() { if stat.starts_with('Z') { c.push_str(" <defunct>"); } }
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
                } else { base = format!("[{}]", base); }
                Some(base)
            }
        }
    } else { None };
    if cli.env_after_command {
        let envs = libproc::read_proc_environ(pid).unwrap_or_default();
        if !envs.is_empty() {
            let base = cmd_full2.clone().unwrap_or_else(|| cmd2.clone());
            let env_str = envs.join(" ");
            cmd_full2 = Some(format!("{} {}", base, env_str));
        } else if cmd_full2.is_none() { cmd_full2 = Some(cmd2.clone()); }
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

fn push_thread_rows_for_pid(ctx: &mut RunCtx, pid: i32) {
    if !ctx.cli.threads_m { return; }
    if let Ok(tids) = libproc::list_task_tids(pid) {
        for tid in tids {
            if let Some(tst) = libproc::thread_stack_for(pid, tid, &ctx.items) {
                let row = build_thread_row(ctx.cli, pid, &tst);
                ctx.rows.push(row);
            }
        }
    }
}

fn should_skip_entry(st: &PidsStack) -> bool {
    let unknown_cmd = st.comm.is_none() && match st.cmdline.as_ref() { Some(v) => v.is_empty(), None => true };
    let stat_missing = st.stat.is_none();
    unknown_cmd && stat_missing
}

fn next_stack(info: &mut PidsInfo, threads_info: &mut Option<ThreadsInfo>) -> Option<PidsStack> {
    if let Some(ref mut ti) = threads_info { libproc::threads_get(ti, FetchType::Next) } else { libproc::pids_get(info, FetchType::Next) }
}

fn collect_rows_for_stack(ctx: &mut RunCtx, st: PidsStack) {
    if !crate::select::keep_by_filters(ctx.cli, &st, &ctx.self_ctx, &ctx.filters, ctx.quick, ctx.any_sel) { return; }
    let tty = tty_display(&st.tty_name);
    update_available_ttys(&tty, &mut ctx.available_ttys);
    if should_skip_entry(&st) { return; }
    let row = build_row(ctx.cli, &st);
    ctx.rows.push(row);
    if !ctx.threads_iterating { push_thread_rows_for_pid(ctx, st.pid); }
}

pub fn run(cli: &parser::Cli) {
    let self_ctx = read_self_ctx();

    let items = global::pids_items(cli);
    let mut info = if !cli.quick_pid.is_empty() || cli.q_used_count > 0 {
        libproc::pids_new_from_list(&items[..], &cli.quick_pid)
    } else if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        // Placeholder container; we'll use threads_info below
        libproc::pids_new(&items[..])
    } else {
        libproc::pids_new(&items[..])
    };
    let mut threads_info = if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        Some(libproc::threads_new(&items[..]))
    } else {
        None
    };
    let filters = match build_filters(cli) {
        Ok(f) => f,
        Err(_) => return,
    };
    let quick = quick_mode(cli);
    let any_sel = any_selection(cli, &filters);
    let threads_iterating = threads_info.is_some();
    let mut ctx = RunCtx::new(
        cli,
        self_ctx,
        filters,
        &items[..],
        threads_iterating,
        quick,
        any_sel,
    );
    loop {
        let maybe = next_stack(&mut info, &mut threads_info);
        let st = match maybe { Some(s) => s, None => break };
        collect_rows_for_stack(&mut ctx, st);
    }
    if verify_tty_filters(cli, &ctx.filters, &ctx.available_ttys).is_err() {
        return;
    }
    if !cli.sort_keys.is_empty() {
        apply_sort(&mut ctx.rows[..], &cli.sort_keys);
    }
    dispatch_print(cli, &ctx.rows);
}
