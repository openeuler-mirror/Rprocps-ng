use super::Row;
use super::layout::{CellSpec, Align, LayoutSpec};

const THREADS_L_SPECS: [CellSpec; 6] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 5, align: Align::Right },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const THREADS_L_SEPS: [&str; 5] = [" ", " ", " ", " ", " "];
pub const THREADS_L_SPEC: LayoutSpec = LayoutSpec { specs: &THREADS_L_SPECS, seps: &THREADS_L_SEPS };

const THREADS_DEFAULT_SPECS: [CellSpec; 4] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Left },
    CellSpec { width: 9, align: Align::Right },
];
const THREADS_DEFAULT_SEPS: [&str; 3] = [" ", " ", " "];
pub const THREADS_DEFAULT_SPEC: LayoutSpec = LayoutSpec { specs: &THREADS_DEFAULT_SPECS, seps: &THREADS_DEFAULT_SEPS };

pub fn print_threads_l(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "LWP".to_string(), "NLWP".to_string(), "TTY".to_string(), "STAT".to_string(), "TIME".to_string()];
    let header = THREADS_L_SPEC.prefix(&header_vals, true);
    println!("{}COMMAND", header);
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let lwp = r.lwp.unwrap_or(0);
        let nlwp = r.nlwp.unwrap_or(0);
        let values = vec![format!("{}", r.pid), format!("{}", lwp), format!("{}", nlwp), r.tty.clone(), stat.to_string(), r.time.clone()];
        let prefix = THREADS_L_SPEC.prefix(&values, true);
        println!("{}{}", prefix, cmd);
    }
}

pub fn print_threads_default(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "LWP".to_string(), "TTY".to_string(), "TIME".to_string()];
    let header = THREADS_DEFAULT_SPEC.prefix(&header_vals, true);
    println!("{}CMD", header);
    for r in rows {
        let lwp = r.lwp.unwrap_or(r.pid);
        let values = vec![format!("{}", r.pid), format!("{}", lwp), r.tty.clone(), r.time.clone()];
        let prefix = THREADS_DEFAULT_SPEC.prefix(&values, true);
        println!("{}{}", prefix, r.cmd);
    }
}

pub fn print_threads_spid_default(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "SPID".to_string(), "TTY".to_string(), "TIME".to_string()];
    let header = THREADS_DEFAULT_SPEC.prefix(&header_vals, true);
    println!("{}CMD", header);
    for r in rows {
        let spid = r.lwp.unwrap_or(r.pid);
        let values = vec![format!("{}", r.pid), format!("{}", spid), r.tty.clone(), r.time.clone()];
        let prefix = THREADS_DEFAULT_SPEC.prefix(&values, true);
        println!("{}{}", prefix, r.cmd);
    }
}

const THREADS_SPID_SPECS: [CellSpec; 5] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 8, align: Align::Left },
    CellSpec { width: 4, align: Align::Left },
    CellSpec { width: 6, align: Align::Right },
];
const THREADS_SPID_SEPS: [&str; 4] = [" ", " ", " ", " "];
pub const THREADS_SPID_SPEC: LayoutSpec = LayoutSpec { specs: &THREADS_SPID_SPECS, seps: &THREADS_SPID_SEPS };

pub fn print_threads_spid(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "SPID".to_string(), "TTY".to_string(), "STAT".to_string(), "TIME".to_string()];
    let header = THREADS_SPID_SPEC.prefix(&header_vals, true);
    println!("{}COMMAND", header);
    for r in rows {
        let stat = r.stat.as_deref().unwrap_or("");
        let cmd = r.cmd_full.as_deref().unwrap_or(&r.cmd);
        let spid = r.lwp.unwrap_or(r.pid);
        let values = vec![format!("{}", r.pid), format!("{}", spid), r.tty.clone(), stat.to_string(), r.time.clone()];
        let prefix = THREADS_SPID_SPEC.prefix(&values, true);
        println!("{}{}", prefix, cmd);
    }
}