use crate::cli;
use crate::format::Row;
use crate::selection::{Filters, SelfCtx};
use libproc::PidItem;

pub struct RunCtx<'a> {
    pub cli: &'a cli::Cli,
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
        cli: &'a cli::Cli,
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
