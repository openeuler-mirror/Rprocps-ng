use super::Row;
use super::layout::{Style, fit_end, CellSpec, Align, LayoutSpec, Formatter};
const BSD_A_SPECS: [CellSpec; 4] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const BSD_A_SEPS: [&str; 3] = [" ", " ", " "];
/// BSD 简表布局（PID/TTY/STAT/TIME + COMMAND）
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
const BSD_LONG_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", "", " ", " ", " ", " "];
/// BSD 长表布局（含 VSZ/RSS/WCHAN 等）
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
const BSD_LONG_C_SEPS: [&str; 12] = [" ", " ", " ", " ", " ", " ", "", " ", " ", " ", " ", " "];
/// BSD 长表布局（含调度类 CLS）
pub const BSD_LONG_C: LayoutSpec = LayoutSpec { specs: &BSD_LONG_C_SPECS, seps: &BSD_LONG_C_SEPS };

pub const BSD_A_HDRS: [&str; 4] = ["PID", "TTY", "STAT", "TIME"];
pub const BSD_LONG_HDRS: [&str; 12] = ["F","UID","PID","PPID","PRI","NI","VSZ","RSS","WCHAN","STAT","TTY","TIME"];
pub const BSD_LONG_C_HDRS: [&str; 13] = ["F","UID","PID","PPID","CLS","PRI","NI","VSZ","RSS","WCHAN","STAT","TTY","TIME"];

pub const BSD_A_STYLE: Style = Style { spec: &BSD_A, labels: &BSD_A_HDRS, tail: "COMMAND", truncate: true };
pub const BSD_LONG_STYLE: Style = Style { spec: &BSD_LONG, labels: &BSD_LONG_HDRS, tail: "COMMAND", truncate: true };
pub const BSD_LONG_C_STYLE: Style = Style { spec: &BSD_LONG_C, labels: &BSD_LONG_C_HDRS, tail: "COMMAND", truncate: true };

/// 打印 BSD 简表（PID/TTY/STAT/TIME + COMMAND）
pub(crate) struct BsdAFormatter;

impl Formatter for BsdAFormatter {
    fn style(&self) -> &Style { &BSD_A_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        let stat = r.stat.as_deref().unwrap_or("");
        vec![
            format!("{}", r.pid),
            r.tty.clone(),
            stat.to_string(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String {
        r.cmd_full.as_deref().unwrap_or(&r.cmd).to_string()
    }
}

pub(crate) static BSD_A_FORMATTER: BsdAFormatter = BsdAFormatter;

/// 打印 BSD 长表（含 VSZ/RSS/WCHAN 等）
pub(crate) struct BsdLongFormatter;

impl Formatter for BsdLongFormatter {
    fn style(&self) -> &Style { &BSD_LONG_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let stat = r.stat.as_deref().unwrap_or("");
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        vec![
            format!("{}", fsum),
            format!("{}", uid),
            format!("{}", r.pid),
            format!("{}", ppid),
            format!("{}", pri_disp),
            format!("{}", ni),
            format!("{}", vsz),
            format!("{}", rss),
            w,
            stat.to_string(),
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String {
        r.cmd_full.as_deref().unwrap_or(&r.cmd).to_string()
    }
}

pub(crate) static BSD_LONG_FORMATTER: BsdLongFormatter = BsdLongFormatter;

/// 打印 BSD 长表（含调度类 CLS）
pub(crate) struct BsdLongCFormatter;

impl Formatter for BsdLongCFormatter {
    fn style(&self) -> &Style { &BSD_LONG_C_STYLE }
    fn values(&self, r: &Row) -> Vec<String> {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let stat = r.stat.as_deref().unwrap_or("");
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        vec![
            format!("{}", fsum),
            format!("{}", uid),
            format!("{}", r.pid),
            format!("{}", ppid),
            cls.to_string(),
            format!("{}", pri_disp),
            format!("{}", ni),
            format!("{}", vsz),
            format!("{}", rss),
            w,
            stat.to_string(),
            r.tty.clone(),
            r.time.clone(),
        ]
    }
    fn body(&self, r: &Row) -> String {
        r.cmd_full.as_deref().unwrap_or(&r.cmd).to_string()
    }
}

pub(crate) static BSD_LONG_C_FORMATTER: BsdLongCFormatter = BsdLongCFormatter;