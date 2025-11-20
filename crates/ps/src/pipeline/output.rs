//! 渲染分发：根据 CLI 开关选择 `PsFormat` 并打印输出
//!
//! 职责：
//! - 复刻上游格式选择判定树（BSD/GNU 人格位与线程视图）
//! - 统一委托 `format::render(fmt, rows)` 输出
//!
//! 兼容性：分支条件与优先级与上游一致，确保列布局与表头匹配。
use crate::cli;
use crate::format::{self, Row};

pub fn dispatch_print(cli: &cli::Cli, rows: &[Row]) {
    let fmt = if cli.opt_long_l {
        if cli.bsd_long_personality {
            if cli.opt_c_sched {
                format::PsFormat::BsdLongC
            } else {
                format::PsFormat::BsdLong
            }
        } else if cli.opt_c_sched {
            format::PsFormat::SysvLongC
        } else {
            format::PsFormat::SysvLong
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
            format::PsFormat::ThreadsL
        } else {
            format::PsFormat::ThreadsDefault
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
            format::PsFormat::ThreadsSpid
        } else {
            format::PsFormat::ThreadsSpidDefault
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
        format::PsFormat::BsdShort
    } else {
        format::PsFormat::Default
    };
    format::render(fmt, rows);
}
