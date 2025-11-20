//! 默认输出风格模块：缺省 `ps` 列布局与渲染
//!
//! 列布局为 PID/TTY/TIME，并在末尾拼接 CMD。线程行以 "-" 代替命令体，保持与上游一致。
use super::layout::{Align, CellSpec, Formatter, LayoutSpec, Style};
use super::Row;

const DEFAULT_SPECS: [CellSpec; 3] = [
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Left,
    },
    CellSpec {
        width: 9,
        align: Align::Right,
    },
];
const DEFAULT_SEPS: [&str; 2] = [" ", " "];
/// 缺省布局（PID/TTY/TIME + CMD）
pub const DEFAULT_SPEC: LayoutSpec = LayoutSpec {
    specs: &DEFAULT_SPECS,
    seps: &DEFAULT_SEPS,
};

pub const DEFAULT_HDRS: [&str; 3] = ["PID", "TTY", "TIME"];

pub const DEFAULT_STYLE: Style = Style {
    spec: &DEFAULT_SPEC,
    labels: &DEFAULT_HDRS,
    tail: "CMD",
    truncate: false,
};

pub(crate) struct DefaultFormatter;

impl Formatter for DefaultFormatter {
    fn style(&self) -> &Style {
        &DEFAULT_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        if r.is_thread {
            let mut v = Vec::with_capacity(3);
            v.push("-".to_string());
            v.push("-".to_string());
            v.push(r.time.clone());
            v
        } else {
            let mut v = Vec::with_capacity(3);
            v.push(r.pid.to_string());
            v.push(r.tty.clone());
            v.push(r.time.clone());
            v
        }
    }
    fn body(&self, r: &Row) -> String {
        if r.is_thread {
            "-".to_string()
        } else {
            r.cmd.clone()
        }
    }
}

pub(crate) static DEFAULT_FORMATTER: DefaultFormatter = DefaultFormatter;
