//! 选择器校验：TTY/输入合法性与错误路径复刻
//!
//! 职责：
//! - 校验 TTY 过滤器与空白列表错误路径（GNU 语义）
//! - 对齐上游错误输出与帮助分发行为
//!
//! 兼容性：错误消息与触发条件严格与 procps-ng 一致。
use super::Filters;
use crate::parser;

pub fn verify_tty_filters(
    cli: &parser::Cli,
    f: &Filters,
    available_ttys: &[String],
) -> Result<(), ()> {
    if !f.tty_filters.is_empty() && !cli.t_bsd_personality {
        for t in &f.tty_filters {
            if t == "?" {
                continue;
            }
            if available_ttys.binary_search(t).is_err() {
                eprintln!("error: TTY could not be found ");
                crate::help::print_upstream_help_stderr();
                return Err(());
            }
        }
    }
    Ok(())
}
