use crate::pipeline::Row;

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Right,
}

pub struct CellSpec {
    pub width: usize,
    pub align: Align,
}

pub fn fit_end(s: &str, max: usize) -> String {
    let mut out = s.to_string();
    if out.len() > max { out.truncate(max); }
    out
}

pub fn flags_sum(flags: Option<i32>) -> i32 {
    const PF_FORKNOEXEC: i32 = 0x00000040;
    const PF_SUPERPRIV: i32 = 0x00000100;
    match flags {
        Some(fl) => ((fl & PF_FORKNOEXEC != 0) as i32) * 1 + ((fl & PF_SUPERPRIV != 0) as i32) * 4,
        None => 0,
    }
}

pub fn cmd_body(r: &Row) -> String {
    r.cmd_full.as_deref().unwrap_or(&r.cmd).to_string()
}

pub fn display_stat(r: &Row) -> String {
    r.stat.as_deref().unwrap_or("").to_string()
}

pub fn line_with_body(prefix: &str, body: &str) -> String {
    if libproc::stdout_is_tty() {
        let cols: usize = libproc::screen_cols();
        let remain = cols.saturating_sub(prefix.len());
        let mut b = body.to_string();
        if b.len() > remain { b.truncate(remain); }
        format!("{}{}", prefix, b)
    } else {
        format!("{}{}", prefix, body)
    }
}

pub fn fmt_line(spec: &LayoutSpec, values: &[String], body: &str, truncate: bool) -> String {
    let prefix = spec.prefix(values, true);
    if truncate { line_with_body(&prefix, body) } else { format!("{}{}", prefix, body) }
}

pub fn fmt_head(spec: &LayoutSpec, labels: &[&str], tail: &str) -> String {
    let head = spec.header(labels);
    format!("{}{}", head, tail)
}

pub struct Style {
    pub spec: &'static LayoutSpec,
    pub labels: &'static [&'static str],
    pub tail: &'static str,
    pub truncate: bool,
}

impl Style {
    pub fn header(&self) -> String { fmt_head(self.spec, self.labels, self.tail) }
    pub fn line(&self, values: &[String], body: &str) -> String { fmt_line(self.spec, values, body, self.truncate) }
}

pub fn fmt_cell(s: &str, width: usize, align: Align) -> String {
    match align { Align::Left => format!("{:<width$}", s, width = width), Align::Right => format!("{:>width$}", s, width = width) }
}

pub fn fmt_prefix(values: &[String], specs: &[CellSpec], seps: &[&str], trailing_space: bool) -> String {
    let mut out = String::new();
    for (i, (val, spec)) in values.iter().zip(specs.iter()).enumerate() {
        if i > 0 { let sep = seps.get(i - 1).copied().unwrap_or(" "); out.push_str(sep); }
        out.push_str(&fmt_cell(val, spec.width, spec.align));
    }
    if trailing_space { out.push(' '); }
    out
}

pub struct LayoutSpec { pub specs: &'static [CellSpec], pub seps: &'static [&'static str] }

impl LayoutSpec {
    pub fn prefix(&self, values: &[String], trailing_space: bool) -> String {
        debug_assert_eq!(self.specs.len().saturating_sub(1), self.seps.len());
        fmt_prefix(values, self.specs, self.seps, trailing_space)
    }
    pub fn header(&self, labels: &[&str]) -> String {
        let values: Vec<String> = labels.iter().map(|s| s.to_string()).collect();
        self.prefix(&values, true)
    }
}

pub trait Formatter {
    fn style(&self) -> &Style;
    fn values(&self, row: &Row) -> Vec<String>;
    fn body(&self, row: &Row) -> String;
    fn print(&self, rows: &[Row]) { let mut out = std::io::stdout(); self.print_to(&mut out, rows); }
    fn print_to(&self, w: &mut dyn std::io::Write, rows: &[Row]) {
        let header = self.style().header();
        let _ = writeln!(w, "{}", header);
        for r in rows { let vals = self.values(r); let body = self.body(r); let line = self.style().line(&vals, &body); let _ = writeln!(w, "{}", line); }
    }
}