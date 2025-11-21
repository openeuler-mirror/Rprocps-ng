//! 运行器：连接 CLI、选择器与流水线并驱动一次渲染
//!
//! 职责：
//! - 构建 libproc 采集项与迭代器（进程或线程）
//! - 从 CLI 派生过滤器与运行时上下文，迭代堆栈收集 `Row`
//! - 应用排序并根据开关选择渲染格式，保持与上游一致
//!
//! 兼容性：错误路径与 quick/线程人格位逻辑复刻 procps-ng；输出经 `format` 层统一处理。

use crate::cli;
use crate::pipeline::{collect_rows_for_stack, next_stack, RunCtx};
use crate::display::dispatch_print;
use crate::select::{
    any_selection, build_filters, quick_mode, read_self_ctx, verify_tty_filters,
};
use crate::sortformat::apply_sort;
use libproc::PidItem;

pub fn run(cli: &cli::Cli) {
    let self_ctx = read_self_ctx();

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
        libproc::pids_new_from_list(&items, &cli.quick_pid)
    } else if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        // Placeholder container; we'll use threads_info below
        libproc::pids_new(&items)
    } else {
        libproc::pids_new(&items)
    };
    let mut threads_info = if cli.h_threads || cli.l_threads || cli.threads_t_cap {
        Some(libproc::threads_new(&items))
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
        &items,
        threads_iterating,
        quick,
        any_sel,
    );
    loop {
        let maybe = next_stack(&mut info, &mut threads_info);
        let st = match maybe {
            Some(s) => s,
            None => break,
        };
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
