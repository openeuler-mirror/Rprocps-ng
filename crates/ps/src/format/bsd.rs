use super::Row;
use super::layout::{fit_end, line_with_body, CellSpec, Align, LayoutSpec};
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
const BSD_LONG_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", "", " ", " ", " ", " "];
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
pub const BSD_LONG_C: LayoutSpec = LayoutSpec { specs: &BSD_LONG_C_SPECS, seps: &BSD_LONG_C_SEPS };

pub fn print_bsd_a(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "TTY".to_string(), "STAT".to_string(), "TIME".to_string()];
    let header = BSD_A.prefix(&header_vals, true);
    println!("{}COMMAND", header);
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let values = vec![
            format!("{}", r.pid),
            r.tty.clone(),
            stat.to_string(),
            r.time.clone(),
        ];
        let prefix = BSD_A.prefix(&values, true);
        let line = line_with_body(&prefix, cmd);
        println!("{}", line);
    }
}

pub fn print_bsd_long(rows: &[Row]) {
    let header_vals = vec![
        "F".to_string(),
        "UID".to_string(),
        "PID".to_string(),
        "PPID".to_string(),
        "PRI".to_string(),
        "NI".to_string(),
        "VSZ".to_string(),
        "RSS".to_string(),
        "WCHAN".to_string(),
        "STAT".to_string(),
        "TTY".to_string(),
        "TIME".to_string(),
    ];
    let header = BSD_LONG.prefix(&header_vals, true);
    println!("{}COMMAND", header);
    for r in rows {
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
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        let values = vec![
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
        ];
        let prefix = BSD_LONG.prefix(&values, true);
        let line = line_with_body(&prefix, cmd);
        println!("{}", line);
    }
}

pub fn print_bsd_long_c(rows: &[Row]) {
    let header_vals = vec![
        "F".to_string(),
        "UID".to_string(),
        "PID".to_string(),
        "PPID".to_string(),
        "CLS".to_string(),
        "PRI".to_string(),
        "NI".to_string(),
        "VSZ".to_string(),
        "RSS".to_string(),
        "WCHAN".to_string(),
        "STAT".to_string(),
        "TTY".to_string(),
        "TIME".to_string(),
    ];
    let header = BSD_LONG_C.prefix(&header_vals, true);
    println!("{}COMMAND", header);
    for r in rows {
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
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        let values = vec![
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
        ];
        let prefix = BSD_LONG_C.prefix(&values, true);
        let line = line_with_body(&prefix, cmd);
        println!("{}", line);
    }
}