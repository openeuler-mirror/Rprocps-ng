use crate::parser;
use crate::display::{dispatch_print, Row, build_row, build_thread_row, tty_display};
use crate::select::{any_selection, build_filters, quick_mode, read_self_ctx, verify_tty_filters, update_available_ttys, keep_by_filters};
use crate::sortformat::apply_sort;
use libproc::{FetchType, PidsInfo, PidsStack, ThreadsInfo, PidItem};

pub fn pids_items(_cli: &parser::Cli) -> Vec<PidItem> {
    vec![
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
    ]
}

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

pub fn next_stack(info: &mut PidsInfo, threads_info: &mut Option<ThreadsInfo>) -> Option<PidsStack> {
    if let Some(ref mut ti) = threads_info { libproc::threads_get(ti, FetchType::Next) } else { libproc::pids_get(info, FetchType::Next) }
}

fn collect_rows_for_stack(ctx: &mut RunCtx, st: PidsStack) {
    if !keep_by_filters(ctx.cli, &st, &ctx.self_ctx, &ctx.filters, ctx.quick, ctx.any_sel) { return; }
    let tty = tty_display(&st.tty_name);
    update_available_ttys(&tty, &mut ctx.available_ttys);
    if should_skip_entry(&st) { return; }
    let row = build_row(ctx.cli, &st);
    ctx.rows.push(row);
    if !ctx.threads_iterating { push_thread_rows_for_pid(ctx, st.pid); }
}

pub fn run(cli: &parser::Cli) {
    let self_ctx = read_self_ctx();

    let items = pids_items(cli);
    let mut info = if !cli.quick_pid.is_empty() || cli.q_used_count > 0 {
        libproc::pids_new_from_list(&items[..], &cli.quick_pid)
    } else if cli.h_threads || cli.l_threads || cli.threads_t_cap {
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