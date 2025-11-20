//! 数据管线模块：运行时上下文、栈迭代收集与输出分发
//!
//! 职责：
//! - `context`：定义与构造运行时上下文 `RunCtx`
//! - `collect`：迭代 `PidsInfo/ThreadsInfo`，构建行数据 `Row`
//! - `output`：按 CLI 开关选择格式并渲染输出
//!
//! 接口：
//! - `RunCtx`：管线运行上下文（包含过滤器、可用 TTY、收集的行等）
//! - `next_stack` / `collect_rows_for_stack`：数据迭代与行收集
//! - `dispatch_print`：最终渲染与打印
//!
//! 兼容性：严格保持与上游 procps-ng 的渲染选择与格式判定逻辑一致。
mod collect;
mod context;
mod output;

pub use collect::{collect_rows_for_stack, next_stack};
pub use context::RunCtx;
pub use output::dispatch_print;
