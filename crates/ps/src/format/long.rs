use super::Row;
use super::layout::{fit_end, CellSpec, Align, LayoutSpec};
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

pub fn print_long(rows: &[Row]) {
    let header_vals = vec![
        "F".to_string(),
        "S".to_string(),
        "UID".to_string(),
        "PID".to_string(),
        "PPID".to_string(),
        "C".to_string(),
        "PRI".to_string(),
        "NI".to_string(),
        "ADDR".to_string(),
        "SZ".to_string(),
        "WCHAN".to_string(),
        "TTY".to_string(),
        "TIME".to_string(),
    ];
    let header = LONG_SPEC.prefix(&header_vals, true);
    println!("{}CMD", header);
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri = r.pri.unwrap_or(0) + 60;
        let ni = r.ni.unwrap_or(0);
        let c = r.c_pcpu.unwrap_or(0);
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let values = vec![
            format!("{}", fsum),
            s.to_string(),
            format!("{}", uid),
            format!("{}", r.pid),
            format!("{}", ppid),
            format!("{}", c),
            format!("{}", pri),
            format!("{}", ni),
            addr.to_string(),
            format!("{}", sz),
            w,
            r.tty.clone(),
            r.time.clone(),
        ];
        let _specs = vec![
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
        let _seps = vec![" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
        let prefix = LONG_SPEC.prefix(&values, true);
        println!("{}{}", prefix, cmd);
    }
}

pub fn print_long_c(rows: &[Row]) {
    let header_vals = vec![
        "F".to_string(),
        "S".to_string(),
        "UID".to_string(),
        "PID".to_string(),
        "PPID".to_string(),
        "CLS".to_string(),
        "PRI".to_string(),
        "ADDR".to_string(),
        "SZ".to_string(),
        "WCHAN".to_string(),
        "TTY".to_string(),
        "TIME".to_string(),
    ];
    let header = LONG_C_SPEC.prefix(&header_vals, true);
    println!("{}CMD", header);
    for r in rows {
        const PF_FORKNOEXEC: i32 = 0x00000040;
        const PF_SUPERPRIV: i32 = 0x00000100;
        let s = r.state_char.unwrap_or(' ');
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_raw = r.pri.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let addr = r.addr.as_deref().unwrap_or("-");
        let sz = r.sz_pages.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let fsum = match r.flags {
            Some(fl) => (if (fl & PF_FORKNOEXEC) != 0 { 1 } else { 0 }) + (if (fl & PF_SUPERPRIV) != 0 { 4 } else { 0 }),
            None => 0,
        };
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let values = vec![
            format!("{}", fsum),
            s.to_string(),
            format!("{}", uid),
            format!("{}", r.pid),
            format!("{}", ppid),
            cls.to_string(),
            format!("{}", pri_raw),
            addr.to_string(),
            format!("{}", sz),
            w,
            r.tty.clone(),
            r.time.clone(),
        ];
        let _specs = vec![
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
        let _seps = vec![" ", " ", " ", " ", " ", " ", " ", " ", " ", " ", " "];
        let prefix = LONG_C_SPEC.prefix(&values, true);
        println!("{}{}", prefix, cmd);
    }
}