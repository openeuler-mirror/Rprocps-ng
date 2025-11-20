//! ps 格式化层：渲染与原生 procps-ng 一致的表格输出
//!
//! 职责
//! - 列布局与风格选择：通过各模块内的 `LayoutSpec` 常量定义列宽、对齐与分隔
//! - 前缀生成：`LayoutSpec::prefix()` 用于生成表头/数据行前缀，保证对齐与间距一致
//! - 行体拼接与截断：`layout::line_with_body()` 按终端列数拼接并截断命令体
//! - 兼容约束：宽度、分隔与截断规则严格对齐 C 版实现（受 `libproc::screen_cols()` 等影响）
//! - 统一复用出口：`format::specs` 分组重导出各风格常量，便于跨模块与测试复用

/// 输出行的结构数据，字段与原生 `ps` 列来源保持同构。
/// 具体风格按需选取/派生字段，始终保证与上游格式一致。
pub struct Row {
    pub pid: i32,
    pub lwp: Option<i32>,
    pub nlwp: Option<i32>,
    pub pri: Option<i32>,
    pub ni: Option<i32>,
    pub cls: Option<String>,
    pub flags: Option<i32>,
    pub state_char: Option<char>,
    pub uid: Option<u32>,
    pub ppid: Option<i32>,
    pub c_pcpu: Option<i32>,
    pub addr: Option<String>,
    pub sz_pages: Option<u64>,
    pub vsz_kib: Option<u64>,
    pub rss_kib: Option<u64>,
    pub wchan: Option<String>,
    pub tty: String,
    pub stat: Option<String>,
    pub time: String,
    pub cmd: String,
    pub cmd_full: Option<String>,
    pub is_thread: bool,
}

/// BSD 风格输出
mod bsd;
/// 默认输出风格（等价于缺省 `ps`）
mod default;
/// 布局类型与工具函数（列对齐、截断、拼接）
mod layout;
/// 长格式输出（`-l` 与 `-lc`）
mod long;
/// 线程视图输出（`-L`/`-T`/`H`）
mod threads;

/// 规范常量重导出：按风格分组的 `LayoutSpec` 常量集合。
mod specs {
    #![allow(unused_imports)]
    pub use super::bsd::{BSD_A, BSD_LONG, BSD_LONG_C};
    pub use super::default::DEFAULT_SPEC;
    pub use super::long::{LONG_C_SPEC, LONG_SPEC};
    pub use super::threads::{THREADS_DEFAULT_SPEC, THREADS_L_SPEC, THREADS_SPID_SPEC};

    pub mod hdrs {
        #![allow(unused_imports)]
        pub use super::super::bsd::{BSD_A_HDRS, BSD_LONG_C_HDRS, BSD_LONG_HDRS};
        pub use super::super::default::DEFAULT_HDRS;
        pub use super::super::long::{LONG_C_HDRS, LONG_HDRS};
        pub use super::super::threads::{
            THREADS_DEFAULT_HDRS, THREADS_L_HDRS, THREADS_SPID_DEFAULT_HDRS, THREADS_SPID_HDRS,
        };
    }

    pub mod styles {
        #![allow(unused_imports)]
        pub use super::super::bsd::{BSD_A_STYLE, BSD_LONG_C_STYLE, BSD_LONG_STYLE};
        pub use super::super::default::DEFAULT_STYLE;
        pub use super::super::long::{LONG_C_STYLE, LONG_STYLE};
        pub use super::super::threads::{
            THREADS_DEFAULT_STYLE, THREADS_L_STYLE, THREADS_SPID_DEFAULT_STYLE, THREADS_SPID_STYLE,
        };
    }
}

#[derive(Clone, Copy)]
pub enum PsFormat {
    Default,
    BsdShort,
    BsdLong,
    BsdLongC,
    SysvLong,
    SysvLongC,
    ThreadsDefault,
    ThreadsL,
    ThreadsSpid,
    ThreadsSpidDefault,
}

pub fn render(fmt: PsFormat, rows: &[Row]) {
    formatter(fmt).print(rows);
}

fn formatter(fmt: PsFormat) -> &'static dyn layout::Formatter {
    match fmt {
        PsFormat::Default => &default::DEFAULT_FORMATTER,
        PsFormat::BsdShort => &bsd::BSD_A_FORMATTER,
        PsFormat::BsdLong => &bsd::BSD_LONG_FORMATTER,
        PsFormat::BsdLongC => &bsd::BSD_LONG_C_FORMATTER,
        PsFormat::SysvLong => &long::LONG_FORMATTER,
        PsFormat::SysvLongC => &long::LONG_C_FORMATTER,
        PsFormat::ThreadsDefault => &threads::THREADS_DEFAULT_FORMATTER,
        PsFormat::ThreadsL => &threads::THREADS_L_FORMATTER,
        PsFormat::ThreadsSpid => &threads::THREADS_SPID_FORMATTER,
        PsFormat::ThreadsSpidDefault => &threads::THREADS_SPID_DEFAULT_FORMATTER,
    }
}

#[cfg(test)]
fn render_to<W: std::io::Write>(mut w: W, fmt: PsFormat, rows: &[Row]) {
    formatter(fmt).print_to(&mut w, rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pid: i32, tty: &str, time: &str, cmd: &str, is_thread: bool) -> Row {
        Row {
            pid,
            lwp: None,
            nlwp: None,
            pri: None,
            ni: None,
            cls: None,
            flags: None,
            state_char: None,
            uid: None,
            ppid: None,
            c_pcpu: None,
            addr: None,
            sz_pages: None,
            vsz_kib: None,
            rss_kib: None,
            wchan: None,
            tty: tty.to_string(),
            stat: None,
            time: time.to_string(),
            cmd: cmd.to_string(),
            cmd_full: None,
            is_thread,
        }
    }

    #[test]
    fn render_default_basic() {
        let rows = vec![
            row(123, "pts/1", "00:00:01", "bash", false),
            row(0, "-", "00:00:00", "-", true),
        ];
        let mut buf = Vec::new();
        render_to(&mut buf, PsFormat::Default, &rows);
        let out = String::from_utf8(buf).unwrap();

        let hdr = specs::styles::DEFAULT_STYLE.header();
        let mut expected = String::new();
        expected.push_str(&format!("{}\n", hdr));
        for r in &rows {
            let values = if r.is_thread {
                vec!["-".to_string(), "-".to_string(), r.time.clone()]
            } else {
                vec![format!("{}", r.pid), r.tty.clone(), r.time.clone()]
            };
            let body = if r.is_thread {
                "-".to_string()
            } else {
                r.cmd.clone()
            };
            let line = specs::styles::DEFAULT_STYLE.line(&values, &body);
            expected.push_str(&format!("{}\n", line));
        }

        assert_eq!(out, expected);
    }
}
