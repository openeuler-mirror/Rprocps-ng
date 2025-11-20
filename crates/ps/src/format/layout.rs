//! ps::format::layout 模块：列格式与拼接的基础工具
//!
//! 提供与原生 procps-ng 一致的列对齐、宽度控制、前缀生成与命令体截断逻辑。
//! - 对齐策略：左右对齐由 `Align` 控制，宽度由 `CellSpec::width` 指定
//! - 前缀生成：`fmt_prefix()` 与 `LayoutSpec::prefix()` 保证列间分隔与末尾空格一致
//! - 命令体拼接：`line_with_body()` 基于终端列数截断，避免溢出污染输出
//! - 兼容依赖：依赖 `libproc::screen_cols()` 等兼容层能力，确保行为与 C 版一致
/// 列对齐枚举：左对齐或右对齐
#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Right,
}

/// 单元格规格：指定列宽与对齐方式
pub struct CellSpec {
    pub width: usize,
    pub align: Align,
}

/// 将字符串末尾截断到最大长度，用于 WCHAN 等尾部字段
pub fn fit_end(s: &str, max: usize) -> String {
    let mut out = s.to_string();
    if out.len() > max {
        out.truncate(max);
    }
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

pub fn cmd_body(r: &super::Row) -> String {
    r.cmd_full.as_deref().unwrap_or(&r.cmd).to_string()
}

pub fn display_stat(r: &super::Row) -> String {
    r.stat.as_deref().unwrap_or("").to_string()
}

/// 以前缀与命令体拼接输出行，并根据终端列数截断命令体
pub fn line_with_body(prefix: &str, body: &str) -> String {
    if libproc::stdout_is_tty() {
        let cols: usize = libproc::screen_cols();
        let remain = cols.saturating_sub(prefix.len());
        let mut b = body.to_string();
        if b.len() > remain {
            b.truncate(remain);
        }
        format!("{}{}", prefix, b)
    } else {
        format!("{}{}", prefix, body)
    }
}

pub fn fmt_line(spec: &LayoutSpec, values: &[String], body: &str, truncate: bool) -> String {
    let prefix = spec.prefix(values, true);
    if truncate {
        line_with_body(&prefix, body)
    } else {
        format!("{}{}", prefix, body)
    }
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
    pub fn header(&self) -> String {
        fmt_head(self.spec, self.labels, self.tail)
    }
    pub fn line(&self, values: &[String], body: &str) -> String {
        fmt_line(self.spec, values, body, self.truncate)
    }
}

/// 按给定宽度与对齐格式化单元格
pub fn fmt_cell(s: &str, width: usize, align: Align) -> String {
    match align {
        Align::Left => format!("{:<width$}", s, width = width),
        Align::Right => format!("{:>width$}", s, width = width),
    }
}

/// 生成行前缀：按 `specs` 定义的列宽/对齐与 `seps` 分隔符组合各值
pub fn fmt_prefix(
    values: &[String],
    specs: &[CellSpec],
    seps: &[&str],
    trailing_space: bool,
) -> String {
    let mut out = String::new();
    for (i, (val, spec)) in values.iter().zip(specs.iter()).enumerate() {
        if i > 0 {
            let sep = seps.get(i - 1).copied().unwrap_or(" ");
            out.push_str(sep);
        }
        out.push_str(&fmt_cell(val, spec.width, spec.align));
    }
    if trailing_space {
        out.push(' ');
    }
    out
}

/// 布局规范：列规格与分隔符集合
pub struct LayoutSpec {
    pub specs: &'static [CellSpec],
    pub seps: &'static [&'static str],
}

impl LayoutSpec {
    /// 使用布局规范生成行前缀，`trailing_space` 控制末尾空格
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
    fn values(&self, row: &super::Row) -> Vec<String>;
    fn body(&self, row: &super::Row) -> String;
    fn print(&self, rows: &[super::Row]) {
        let mut out = std::io::stdout();
        self.print_to(&mut out, rows);
    }
    fn print_to(&self, w: &mut dyn std::io::Write, rows: &[super::Row]) {
        let header = self.style().header();
        let _ = writeln!(w, "{}", header);
        for r in rows {
            let vals = self.values(r);
            let body = self.body(r);
            let line = self.style().line(&vals, &body);
            let _ = writeln!(w, "{}", line);
        }
    }
}
