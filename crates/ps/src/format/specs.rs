//! ps::format::specs 模块：集中重导出各风格规范与 BSD `L` 格式说明映射
//!
//! 职责：
//! - 重导出各风格的 `LayoutSpec`、表头与样式，便于跨模块复用与测试
//! - 提供 `print_format_specifiers()`，打印与上游 `procps-ng` 一致的格式说明列表
//!
//! 兼容性：
//! - 列宽、对齐与标题来源保持与 C 版一致
//! - `L` 输出的键名与标题映射逐项对齐上游顺序与内容

#![allow(unused_imports)]

// 风格规范重导出
pub use super::bsd::{BSD_A, BSD_LONG, BSD_LONG_C};
pub use super::default::DEFAULT_SPEC;
pub use super::long::{LONG_C_SPEC, LONG_SPEC};
pub use super::threads::{THREADS_DEFAULT_SPEC, THREADS_L_SPEC, THREADS_SPID_SPEC};

// 表头重导出
pub mod hdrs {
    pub use super::super::bsd::{BSD_A_HDRS, BSD_LONG_C_HDRS, BSD_LONG_HDRS};
    pub use super::super::default::DEFAULT_HDRS;
    pub use super::super::long::{LONG_C_HDRS, LONG_HDRS};
    pub use super::super::threads::{
        THREADS_DEFAULT_HDRS, THREADS_L_HDRS, THREADS_SPID_DEFAULT_HDRS, THREADS_SPID_HDRS,
    };
}

// 样式重导出
pub mod styles {
    pub use super::super::bsd::{BSD_A_STYLE, BSD_LONG_C_STYLE, BSD_LONG_STYLE};
    pub use super::super::default::DEFAULT_STYLE;
    pub use super::super::long::{LONG_C_STYLE, LONG_STYLE};
    pub use super::super::threads::{
        THREADS_DEFAULT_STYLE, THREADS_L_STYLE, THREADS_SPID_DEFAULT_STYLE, THREADS_SPID_STYLE,
    };
}

// 已迁移到 `output` 模块
