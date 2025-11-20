use super::Row;
use super::layout::{CellSpec, Align, LayoutSpec};

const DEFAULT_SPECS: [CellSpec; 3] = [
    CellSpec { width: 7, align: Align::Right },
    CellSpec { width: 7, align: Align::Left },
    CellSpec { width: 9, align: Align::Right },
];
const DEFAULT_SEPS: [&str; 2] = [" ", " "];
pub const DEFAULT_SPEC: LayoutSpec = LayoutSpec { specs: &DEFAULT_SPECS, seps: &DEFAULT_SEPS };

pub fn print_default(rows: &[Row]) {
    let header_vals = vec!["PID".to_string(), "TTY".to_string(), "TIME".to_string()];
    let header = DEFAULT_SPEC.prefix(&header_vals, true);
    println!("{}CMD", header);
    for r in rows {
        let values = if r.is_thread {
            vec!["-".to_string(), "-".to_string(), r.time.clone()]
        } else {
            vec![format!("{}", r.pid), r.tty.clone(), r.time.clone()]
        };
        let prefix = DEFAULT_SPEC.prefix(&values, true);
        let body = if r.is_thread { "-".to_string() } else { r.cmd.clone() };
        println!("{}{}", prefix, body);
    }
}