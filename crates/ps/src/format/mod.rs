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

/// 默认输出风格（等价于缺省 `ps`）
pub mod default;
/// BSD 风格输出
pub mod bsd;
/// 长格式输出（`-l` 与 `-lc`）
pub mod long;
/// 线程视图输出（`-L`/`-T`/`H`）
pub mod threads;
/// 布局类型与工具函数（列对齐、截断、拼接）
pub mod layout;

pub use default::print_default;
pub use bsd::{print_bsd_a, print_bsd_long, print_bsd_long_c};
pub use long::{print_long, print_long_c};
pub use threads::{
    print_threads_default,
    print_threads_l,
    print_threads_spid,
    print_threads_spid_default,
};

/// 规范常量重导出：按风格分组的 `LayoutSpec` 常量集合。
pub mod specs {
    #![allow(unused_imports)]
    pub use super::bsd::{BSD_A, BSD_LONG, BSD_LONG_C};
    pub use super::default::DEFAULT_SPEC;
    pub use super::long::{LONG_SPEC, LONG_C_SPEC};
    pub use super::threads::{THREADS_L_SPEC, THREADS_DEFAULT_SPEC, THREADS_SPID_SPEC};
}
