//! Rprocps-ng 通用工具层：`local`
//!
//! 本 crate 对应上游 procps-ng 的 `local/` 目录，集中承载跨工具复用、与 `/proc` 解析无关的通用能力。
//! 在 Rprocps-ng 中，它与 `libproc`（核心能力）和二进制工具（如 `ps`、`free`、`uptime`）并行存在，
//! 旨在提高模块化程度、可读性与可维护性。
//!
//! 目标
//! - 映射并现代化上游 `local/` 的组件：`c.h`、`nls.h`、`strutils.*`、`fileutils.*`、`signals.*`、`units.*` 等
//! - 避免 `unsafe`，采用 Rust 类型系统与标准库实现相同语义
//! - 提供清晰子模块：`parse`、`fs`、`fmt`、`nls`、`signals`、`units`
//!
//! 与上游目录的对应关系
//! - `c.h` / `xalloc.h`：退出与错误宏 → 统一交由 `libproc::errors`，本层只提供轻量辅助
//! - `nls.h`：国际化辅助 → 预留接口，后续用 feature 门控集成
//! - `strutils.*`：安全解析 → `parse` 子模块提供安全数值/浮点解析
//! - `fileutils.*`：I/O便捷封装 → `fs` 子模块提供只读文件访问封装
//! - `signals.*`：信号名/映射 → `signals` 子模块提供跨平台最小集
//! - `units.*`：单位换算与规模选择 → `units` 子模块复用 `libproc::compat::pagesize` 等能力
//!
//! 示例
//! ```rust,ignore
//! use local::{parse, fs, fmt};
//!
//! let n = parse::i64_or_err("42", "invalid number")?;
//! let s = fs::read_to_string("/proc/loadavg")?;
//! let col = fmt::pad_right("STAT", 5);
//! ```
//!
//! 注意
//! - 当前版本仅提供模块级文档与结构占位；具体实现将按需逐步补充并与各工具集成。

pub mod fmt;
pub mod fs;
pub mod nls;
pub mod parse;
pub mod signals;
pub mod units;
