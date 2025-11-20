//! 进程/线程选择模块：构建过滤器、校验输入、应用选择规则
//!
//! 职责：
//! - 构建 Filters（PID/PPID/Session/TTY/UID/GID 等）
//! - 校验 TTY 等输入合法性，保持与上游错误路径一致
//! - 在迭代堆栈时应用选择规则（GNU/BSD 语义兼容）
//!
//! 结构：
//! - `filters`：过滤器结构与构建逻辑
//! - `validators`：校验逻辑（TTY 存在性等）
//! - `self_ctx`：自身上下文采集（TTY/有效 UID）
//!
//! 接口：
//! - `build_filters(cli)`：从 CLI 构建过滤器集合
//! - `verify_tty_filters(cli, f, available_ttys)`：校验 TTY 过滤器
//! - `read_self_ctx()`：采集当前进程上下文
//! - `keep_by_filters(...)`：判断是否保留某条栈记录
//! - `quick_mode(cli)`：是否进入 quick 模式
//! - `any_selection(cli, f)`：是否存在任一选择条件
//!
//! 兼容性：遵循 procps-ng 的选择行为与优先级，包含 r/a/x/t/H 等 BSD 人格位的组合语义。
use crate::cli;
use libproc::PidsStack;

mod filters;
mod self_ctx;
mod validators;

pub use filters::{build_filters, Filters};
pub use self_ctx::{read_self_ctx, SelfCtx};
pub use validators::verify_tty_filters;

/// quick 模式：存在 `q/-q/--quick-pid` 则开启，用于限制组合与早退
pub fn quick_mode(cli: &cli::Cli) -> bool {
    !cli.quick_pid.is_empty() || cli.q_used_count > 0
}

/// 是否存在任一选择条件（含 GNU 与 BSD 选择位及列表过滤器）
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

/// 当前栈记录是否与自身 TTY 相同（优先使用编号，其次名称）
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

/// 栈记录是否具备有效 TTY（编号非 0 或名称存在）
fn has_tty(st: &PidsStack) -> bool {
    match (st.tty_nr, &st.tty_name) {
        (Some(nr), _) if nr != 0 => true,
        (_, Some(_)) => true,
        _ => false,
    }
}

/// 是否匹配 `-C` 提供的命令名（考虑 15/16 长度截断与 `<defunct>`）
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

/// 按选择规则判定是否保留：
/// - 先聚合联合选择（a/d/A/e/x/t/H 等以及列表过滤）
/// - 再处理 `r` 运行中限定（依赖 on_tty/base 组合）
/// - quick 模式与 deselect 反转按上游优先级处理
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
