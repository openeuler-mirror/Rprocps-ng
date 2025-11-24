use super::layout::{cmd_body, fit_end, flags_sum, Align, CellSpec, Formatter, LayoutSpec, Style};
use crate::pipeline::Row;

const LONG_SPECS: [CellSpec; 13] = [
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 2, align: Align::Right },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 8, align: Align::Right },
];
const LONG_SEPS: [&str; 12] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
pub const LONG_SPEC: LayoutSpec = LayoutSpec { specs: &LONG_SPECS, seps: &LONG_SEPS };

const LONG_C_SPECS: [CellSpec; 12] = [
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 3, align: Align::Left },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 8, align: Align::Right },
];
const LONG_C_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
pub const LONG_C_SPEC: LayoutSpec = LayoutSpec { specs: &LONG_C_SPECS, seps: &LONG_C_SEPS };

pub const LONG_HDRS: [&str; 13] = ["F", "S", "UID", "PID", "PPID", "C", "PRI", "NI", "ADDR", "SZ", "WCHAN", "TTY", "TIME"];
pub const LONG_C_HDRS: [&str; 12] = ["F", "S", "UID", "PID", "PPID", "CLS", "PRI", "ADDR", "SZ", "WCHAN", "TTY", "TIME"];

pub const LONG_STYLE: Style = Style { spec: &LONG_SPEC, labels: &LONG_HDRS, tail: "CMD", truncate: false };
pub const LONG_C_STYLE: Style = Style { spec: &LONG_C_SPEC, labels: &LONG_C_HDRS, tail: "CMD", truncate: false };

pub(crate) struct LongFormatter;
impl Formatter for LongFormatter {
    fn style(&self) -> &Style { &LONG_STYLE }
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
        vec![
            flags_sum(r.flags).to_string(),
            s.to_string(),
            uid.to_string(),
            r.pid.to_string(),
            ppid.to_string(),
            c.to_string(),
            pri.to_string(),
            ni.to_string(),
            addr.to_string(),
            sz.to_string(),
            w,
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String { cmd_body(r) }
}
pub(crate) static LONG_FORMATTER: LongFormatter = LongFormatter;

pub(crate) struct LongCFormatter;
impl Formatter for LongCFormatter {
    fn style(&self) -> &Style { &LONG_C_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_raw = r.pri.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        vec![
            flags_sum(r.flags).to_string(),
            s.to_string(),
            uid.to_string(),
            r.pid.to_string(),
            ppid.to_string(),
            cls.to_string(),
            pri_raw.to_string(),
            addr.to_string(),
            sz.to_string(),
            w,
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String { cmd_body(r) }
}
pub(crate) static LONG_C_FORMATTER: LongCFormatter = LongCFormatter;