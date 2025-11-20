//! 线程视图输出模块：`-L`/`-T` 与默认线程输出的列布局与渲染
//!
//! - `print_threads_l` 使用 `THREADS_L_SPEC`（LWP/NLWP），展示线程详细列
//! - `print_threads_default` 与 `print_threads_spid_default` 使用 `THREADS_DEFAULT_SPEC`
//! - `print_threads_spid` 使用 `THREADS_SPID_SPEC`（SPID），展示线程标识列
//!
//! 宽度、对齐与分隔与上游保持一致；线程行的命令体处理与进程行一致。
use super::layout::{cmd_body, display_stat, Align, CellSpec, Formatter, LayoutSpec, Style};
use super::Row;

const THREADS_L_SPECS: [CellSpec; 6] = [
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 8,
        align: Align::Left,
    },
    CellSpec {
        width: 4,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
];
const THREADS_L_SEPS: [&str; 5] = [" ", " ", " ", " ", " "];
/// 线程 L 布局（PID/LWP/NLWP/TTY/STAT/TIME）
pub const THREADS_L_SPEC: LayoutSpec = LayoutSpec {
    specs: &THREADS_L_SPECS,
    seps: &THREADS_L_SEPS,
};

const THREADS_DEFAULT_SPECS: [CellSpec; 4] = [
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Left,
    },
    CellSpec {
        width: 9,
        align: Align::Right,
    },
];
const THREADS_DEFAULT_SEPS: [&str; 3] = [" ", " ", " "];
/// 线程缺省布局（PID/LWP/TTY/TIME）
pub const THREADS_DEFAULT_SPEC: LayoutSpec = LayoutSpec {
    specs: &THREADS_DEFAULT_SPECS,
    seps: &THREADS_DEFAULT_SEPS,
};

pub const THREADS_L_HDRS: [&str; 6] = ["PID", "LWP", "NLWP", "TTY", "STAT", "TIME"];
pub const THREADS_L_STYLE: Style = Style {
    spec: &THREADS_L_SPEC,
    labels: &THREADS_L_HDRS,
    tail: "COMMAND",
    truncate: false,
};

pub(crate) struct ThreadsLFormatter;

impl Formatter for ThreadsLFormatter {
    fn style(&self) -> &Style {
        &THREADS_L_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let lwp = r.lwp.unwrap_or(0);
        let nlwp = r.nlwp.unwrap_or(0);
        let mut v = Vec::with_capacity(6);
        v.push(r.pid.to_string());
        v.push(lwp.to_string());
        v.push(nlwp.to_string());
        v.push(r.tty.clone());
        v.push(display_stat(r));
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        cmd_body(r)
    }
}

pub(crate) static THREADS_L_FORMATTER: ThreadsLFormatter = ThreadsLFormatter;

pub const THREADS_DEFAULT_HDRS: [&str; 4] = ["PID", "LWP", "TTY", "TIME"];
pub const THREADS_DEFAULT_STYLE: Style = Style {
    spec: &THREADS_DEFAULT_SPEC,
    labels: &THREADS_DEFAULT_HDRS,
    tail: "CMD",
    truncate: false,
};

pub(crate) struct ThreadsDefaultFormatter;

impl Formatter for ThreadsDefaultFormatter {
    fn style(&self) -> &Style {
        &THREADS_DEFAULT_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let lwp = r.lwp.unwrap_or(r.pid);
        let mut v = Vec::with_capacity(4);
        v.push(r.pid.to_string());
        v.push(lwp.to_string());
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        r.cmd.clone()
    }
}

pub(crate) static THREADS_DEFAULT_FORMATTER: ThreadsDefaultFormatter = ThreadsDefaultFormatter;

pub const THREADS_SPID_HDRS: [&str; 5] = ["PID", "SPID", "TTY", "STAT", "TIME"];
pub const THREADS_SPID_DEFAULT_HDRS: [&str; 4] = ["PID", "SPID", "TTY", "TIME"];
pub const THREADS_SPID_DEFAULT_STYLE: Style = Style {
    spec: &THREADS_DEFAULT_SPEC,
    labels: &THREADS_SPID_DEFAULT_HDRS,
    tail: "CMD",
    truncate: false,
};

pub(crate) struct ThreadsSpidDefaultFormatter;

impl Formatter for ThreadsSpidDefaultFormatter {
    fn style(&self) -> &Style {
        &THREADS_SPID_DEFAULT_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let spid = r.lwp.unwrap_or(r.pid);
        let mut v = Vec::with_capacity(4);
        v.push(r.pid.to_string());
        v.push(spid.to_string());
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        r.cmd.clone()
    }
}

pub(crate) static THREADS_SPID_DEFAULT_FORMATTER: ThreadsSpidDefaultFormatter =
    ThreadsSpidDefaultFormatter;

const THREADS_SPID_SPECS: [CellSpec; 5] = [
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 8,
        align: Align::Left,
    },
    CellSpec {
        width: 4,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
];
const THREADS_SPID_SEPS: [&str; 4] = [" ", " ", " ", " "];
/// 线程 SPID 布局（PID/SPID/TTY/STAT/TIME）
pub const THREADS_SPID_SPEC: LayoutSpec = LayoutSpec {
    specs: &THREADS_SPID_SPECS,
    seps: &THREADS_SPID_SEPS,
};

pub const THREADS_SPID_STYLE: Style = Style {
    spec: &THREADS_SPID_SPEC,
    labels: &THREADS_SPID_HDRS,
    tail: "COMMAND",
    truncate: false,
};

pub(crate) struct ThreadsSpidFormatter;

impl Formatter for ThreadsSpidFormatter {
    fn style(&self) -> &Style {
        &THREADS_SPID_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let spid = r.lwp.unwrap_or(r.pid);
        let mut v = Vec::with_capacity(5);
        v.push(r.pid.to_string());
        v.push(spid.to_string());
        v.push(r.tty.clone());
        v.push(display_stat(r));
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        cmd_body(r)
    }
}

pub(crate) static THREADS_SPID_FORMATTER: ThreadsSpidFormatter = ThreadsSpidFormatter;
