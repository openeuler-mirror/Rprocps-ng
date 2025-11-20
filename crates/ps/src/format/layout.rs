#[derive(Clone, Copy)]
pub enum Align { Left, Right }

pub struct CellSpec { pub width: usize, pub align: Align }

pub fn fit_end(s: &str, max: usize) -> String {
    let mut out = s.to_string();
    if out.len() > max { out.truncate(max); }
    out
}

pub fn line_with_body(prefix: &str, body: &str) -> String {
    let cols: usize = libproc::screen_cols();
    let remain = cols.saturating_sub(prefix.len());
    let mut b = body.to_string();
    if b.len() > remain { b.truncate(remain); }
    format!("{}{}", prefix, b)
}

pub fn fmt_cell(s: &str, width: usize, align: Align) -> String {
    match align {
        Align::Left => format!("{:<width$}", s, width = width),
        Align::Right => format!("{:>width$}", s, width = width),
    }
}

pub fn fmt_prefix(values: &[String], specs: &[CellSpec], seps: &[&str], trailing_space: bool) -> String {
    let mut out = String::new();
    for (i, (val, spec)) in values.iter().zip(specs.iter()).enumerate() {
        if i > 0 {
            let sep = seps.get(i - 1).copied().unwrap_or(" ");
            out.push_str(sep);
        }
        out.push_str(&fmt_cell(val, spec.width, spec.align));
    }
    if trailing_space { out.push(' '); }
    out
}

pub struct LayoutSpec {
    pub specs: &'static [CellSpec],
    pub seps: &'static [&'static str],
}

impl LayoutSpec {
    pub fn prefix(&self, values: &[String], trailing_space: bool) -> String {
        fmt_prefix(values, self.specs, self.seps, trailing_space)
    }
}