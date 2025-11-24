//! 运行时上下文：封装一次渲染所需的状态与数据容器
//!
//! 职责：
//! - 绑定 CLI 状态、自身上下文与过滤器集合
//! - 管理可用 TTY 集与采集到的行数据 `Row`
//! - 保留线程迭代标志、采集项与 quick/选择存在性等执行期开关
//!
//! 兼容性：字段含义与上游 `ps` 的列来源与人格位语义保持一致。
use crate::parser;
use crate::format::Row;
use crate::select::{Filters, SelfCtx};
use libproc::PidItem;

pub struct RunCtx<'a> {
    pub cli: &'a parser::Cli,
    pub self_ctx: SelfCtx,
    pub filters: Filters,
    pub available_ttys: Vec<String>,
    pub rows: Vec<Row>,
    pub threads_iterating: bool,
    pub items: Vec<PidItem>,
    pub quick: bool,
    pub any_sel: bool,
}

impl<'a> RunCtx<'a> {
    pub fn new(
        cli: &'a parser::Cli,
        self_ctx: SelfCtx,
        filters: Filters,
        items: &[PidItem],
        threads_iterating: bool,
        quick: bool,
        any_sel: bool,
    ) -> Self {
        Self {
            cli,
            self_ctx,
            filters,
            available_ttys: Vec::new(),
            rows: Vec::new(),
            threads_iterating,
            items: items.to_vec(),
            quick,
            any_sel,
        }
    }
}
