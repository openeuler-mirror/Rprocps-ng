use crate::parser;
use libproc::PidItem;

pub fn pids_items(_cli: &parser::Cli) -> Vec<PidItem> {
    vec![
        PidItem::Pid,
        PidItem::Ppid,
        PidItem::TtyNr,
        PidItem::UtimeTicks,
        PidItem::StimeTicks,
        PidItem::StarttimeTicks,
        PidItem::Session,
        PidItem::Comm,
        PidItem::Cmdline,
        PidItem::Euid,
        PidItem::Ruid,
        PidItem::Rgid,
        PidItem::Egid,
    ]
}