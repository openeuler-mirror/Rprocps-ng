//! 长格式输出模块：SysV `-l` 与 `-lc` 风格的列布局与渲染
//!
//! - `print_long` 使用 `LONG_SPEC`，包含 F/S/UID/PID/PPID/C/PRI/NI/ADDR/SZ/WCHAN/TTY/TIME + CMD
//! - `print_long_c` 使用 `LONG_C_SPEC`，以 CLS/PRI 等字段替换/组合，保持与上游一致
//! - `PF_FORKNOEXEC`/`PF_SUPERPRIV` 等标志按原生逻辑汇总到 `F` 列
use super::layout::{cmd_body, fit_end, flags_sum, Align, CellSpec, Formatter, LayoutSpec, Style};
use super::Row;
const LONG_SPECS: [CellSpec; 13] = [
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 2,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 8,
        align: Align::Right,
    },
];
const LONG_SEPS: [&str; 12] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
/// SysV 长格式 `-l` 布局（含 F/S/UID/PID/PPID/C/PRI/NI/ADDR/SZ/WCHAN/TTY/TIME）
pub const LONG_SPEC: LayoutSpec = LayoutSpec {
    specs: &LONG_SPECS,
    seps: &LONG_SEPS,
};
const LONG_C_SPECS: [CellSpec; 12] = [
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Left,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 8,
        align: Align::Right,
    },
];
const LONG_C_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
/// SysV 长格式 `-lc` 布局（含 CLS/PRI/ADDR/SZ/WCHAN/TTY/TIME）
pub const LONG_C_SPEC: LayoutSpec = LayoutSpec {
    specs: &LONG_C_SPECS,
    seps: &LONG_C_SEPS,
};

pub const LONG_HDRS: [&str; 13] = [
    "F", "S", "UID", "PID", "PPID", "C", "PRI", "NI", "ADDR", "SZ", "WCHAN", "TTY", "TIME",
];

/// 打印 SysV 长格式 `-l`
pub(crate) struct LongFormatter;

impl Formatter for LongFormatter {
    fn style(&self) -> &Style {
        &LONG_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri = r.pri.unwrap_or(0) + 60;
        let ni = r.ni.unwrap_or(0);
        let c = r.c_pcpu.unwrap_or(0);
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let mut v = Vec::with_capacity(13);
        v.push(flags_sum(r.flags).to_string());
        v.push(s.to_string());
        v.push(uid.to_string());
        v.push(r.pid.to_string());
        v.push(ppid.to_string());
        v.push(c.to_string());
        v.push(pri.to_string());
        v.push(ni.to_string());
        v.push(addr.to_string());
        v.push(sz.to_string());
        v.push(w);
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        cmd_body(r)
    }
}

pub(crate) static LONG_FORMATTER: LongFormatter = LongFormatter;

pub const LONG_C_HDRS: [&str; 12] = [
    "F", "S", "UID", "PID", "PPID", "CLS", "PRI", "ADDR", "SZ", "WCHAN", "TTY", "TIME",
];

/// 打印 SysV 长格式 `-lc`
pub(crate) struct LongCFormatter;

impl Formatter for LongCFormatter {
    fn style(&self) -> &Style {
        &LONG_C_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_raw = r.pri.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let mut v = Vec::with_capacity(12);
        v.push(flags_sum(r.flags).to_string());
        v.push(s.to_string());
        v.push(uid.to_string());
        v.push(r.pid.to_string());
        v.push(ppid.to_string());
        v.push(cls.to_string());
        v.push(pri_raw.to_string());
        v.push(addr.to_string());
        v.push(sz.to_string());
        v.push(w);
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        cmd_body(r)
    }
}

pub(crate) static LONG_C_FORMATTER: LongCFormatter = LongCFormatter;
pub const LONG_STYLE: Style = Style {
    spec: &LONG_SPEC,
    labels: &LONG_HDRS,
    tail: "CMD",
    truncate: false,
};
pub const LONG_C_STYLE: Style = Style {
    spec: &LONG_C_SPEC,
    labels: &LONG_C_HDRS,
    tail: "CMD",
    truncate: false,
};
