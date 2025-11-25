use super::layout::{cmd_body, display_stat, fit_end, flags_sum, Align, CellSpec, Formatter, LayoutSpec, Style};
use crate::display::Row;

const BSD_A_SPECS: [CellSpec; 4] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const BSD_A_SEPS: [&str; 3] = [" ", " ", " "];
pub const BSD_A: LayoutSpec = LayoutSpec { specs: &BSD_A_SPECS, seps: &BSD_A_SEPS };

const BSD_LONG_SPECS: [CellSpec; 12] = [
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 6, align: Align::Right },
    CellSpec { width: 6, align: Align::Right },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const BSD_LONG_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
pub const BSD_LONG: LayoutSpec = LayoutSpec { specs: &BSD_LONG_SPECS, seps: &BSD_LONG_SEPS };

const BSD_LONG_C_SPECS: [CellSpec; 13] = [
    CellSpec { width: 1, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 3, align: Align::Left },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 3, align: Align::Right },
    CellSpec { width: 6, align: Align::Right },
    CellSpec { width: 6, align: Align::Right },
    CellSpec { width: 6, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const BSD_LONG_C_SEPS: [&str; 12] = [" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
pub const BSD_LONG_C: LayoutSpec = LayoutSpec { specs: &BSD_LONG_C_SPECS, seps: &BSD_LONG_C_SEPS };

pub const BSD_A_HDRS: [&str; 4] = ["PID", "TTY", "STAT", "TIME"];
pub const BSD_LONG_HDRS: [&str; 12] = ["F", "UID", "PID", "PPID", "PRI", "NI", "VSZ", "RSS", "WCHAN", "STAT", "TTY", "TIME"];
pub const BSD_LONG_C_HDRS: [&str; 13] = ["F", "UID", "PID", "PPID", "CLS", "PRI", "NI", "VSZ", "RSS", "WCHAN", "STAT", "TTY", "TIME"];

pub const BSD_A_STYLE: Style = Style { spec: &BSD_A, labels: &BSD_A_HDRS, tail: "COMMAND", truncate: true };
pub const BSD_LONG_STYLE: Style = Style { spec: &BSD_LONG, labels: &BSD_LONG_HDRS, tail: "COMMAND", truncate: true };
pub const BSD_LONG_C_STYLE: Style = Style { spec: &BSD_LONG_C, labels: &BSD_LONG_C_HDRS, tail: "COMMAND", truncate: true };

pub(crate) struct BsdAFormatter;
impl Formatter for BsdAFormatter {
    fn style(&self) -> &Style { &BSD_A_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        vec![r.pid.to_string(), r.tty.clone(), display_stat(r), r.time.clone()]
    }
    fn body(&self, r: &Row) -> String { cmd_body(r) }
}
pub(crate) static BSD_A_FORMATTER: BsdAFormatter = BsdAFormatter;

pub(crate) struct BsdLongFormatter;
impl Formatter for BsdLongFormatter {
    fn style(&self) -> &Style { &BSD_LONG_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        vec![
            flags_sum(r.flags).to_string(),
            uid.to_string(),
            r.pid.to_string(),
            ppid.to_string(),
            pri_disp.to_string(),
            ni.to_string(),
            vsz.to_string(),
            rss.to_string(),
            w,
            display_stat(r),
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String { cmd_body(r) }
}
pub(crate) static BSD_LONG_FORMATTER: BsdLongFormatter = BsdLongFormatter;

pub(crate) struct BsdLongCFormatter;
impl Formatter for BsdLongCFormatter {
    fn style(&self) -> &Style { &BSD_LONG_C_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        vec![
            flags_sum(r.flags).to_string(),
            uid.to_string(),
            r.pid.to_string(),
            ppid.to_string(),
            cls.to_string(),
            pri_disp.to_string(),
            ni.to_string(),
            vsz.to_string(),
            rss.to_string(),
            w,
            display_stat(r),
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String { cmd_body(r) }
}
pub(crate) static BSD_LONG_C_FORMATTER: BsdLongCFormatter = BsdLongCFormatter;