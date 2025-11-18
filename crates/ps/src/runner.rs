use crate::cli;
use crate::format::{self, Row};
use libproc::procfs::pids::{self, FetchType, PidItem};

pub fn run(cli: &cli::Cli) {
    let self_pid = std::process::id() as i32;
    let self_stat = match pids::read_proc_stat(self_pid) { Ok(s) => s, Err(_) => pids::StatInfo::default() };
    let self_tty_nr = self_stat.tty_nr;
    let self_tty_name: Option<String> = match pids::read_proc_tty_name(self_pid) { Ok(v) => v, Err(_) => None };

    let items = [PidItem::Pid, PidItem::TtyNr, PidItem::UtimeTicks, PidItem::StimeTicks, PidItem::Session, PidItem::Comm, PidItem::Cmdline];
    let mut info = pids::pids_new(&items);
    let mut rows: Vec<Row> = Vec::new();
    while let Some(st) = pids::pids_get(&mut info, FetchType::Next) {
        let keep = if cli.all_a || cli.all_e {
            true
        } else if cli.opt_a {
            let has_tty = match (st.tty_nr, &st.tty_name) {
                (Some(nr), _) if nr != 0 => true,
                (_, Some(_)) => true,
                _ => false,
            };
            let is_session_leader = match st.session {
                Some(s) => s == st.pid,
                None => false,
            };
            has_tty && !is_session_leader
        } else {
            let mut on_same_tty = false;
            if self_tty_nr != 0 {
                if let Some(nr) = st.tty_nr { on_same_tty = nr == self_tty_nr; }
            } else if let Some(ref mytty) = self_tty_name {
                if let Some(ref tty) = st.tty_name { on_same_tty = *tty == mytty.clone(); }
            }
            on_same_tty
        };
        if !keep { continue; }

        let pid = st.pid;
        let tty = tty_display(&st.tty_name);
        let time = st.time_fmt.clone().unwrap_or_else(|| "00:00:00".to_string());
        let cmd = match st.comm.clone() {
            Some(s) => s,
            None => {
                match st.cmdline.as_ref().and_then(|v| v.get(0)) {
                    Some(s) => s.clone(),
                    None => "?".to_string(),
                }
            }
        };
        rows.push(Row { pid, tty, time, cmd });
    }
    format::print_default(&rows);
}

fn tty_display(name: &Option<String>) -> String {
    match name {
        Some(s) => {
            if let Some(rest) = s.strip_prefix("/dev/") { rest.to_string() } else { s.clone() }
        }
        None => "?".to_string(),
    }
}