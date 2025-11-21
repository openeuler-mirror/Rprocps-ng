use crate::parser;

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

mod layout;
mod bsd;
mod long;
mod threads;
mod default;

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

fn render(fmt: PsFormat, rows: &[Row]) {
    formatter(fmt).print(rows);
}

pub fn dispatch_print(cli: &parser::Cli, rows: &[Row]) {
    let fmt = if cli.opt_long_l {
        if cli.bsd_long_personality {
            if cli.opt_c_sched {
                PsFormat::BsdLongC
            } else {
                PsFormat::BsdLong
            }
        } else if cli.opt_c_sched {
            PsFormat::SysvLongC
        } else {
            PsFormat::SysvLong
        }
    } else if cli.l_threads {
        if cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
        {
            PsFormat::ThreadsL
        } else {
            PsFormat::ThreadsDefault
        }
    } else if cli.threads_t_cap {
        if cli.a_positional
            || cli.r_positional
            || cli.t_positional
            || cli.x_positional
            || cli.p_blank_list
            || cli.ppid_blank_list
            || cli.q_bsd_personality
            || cli.q_blank_list
            || cli.sid_blank_list
            || cli.t_bsd_personality
            || cli.tty_blank_list
            || cli.u_bsd_personality
            || cli.user_blank_list
        {
            PsFormat::ThreadsSpid
        } else {
            PsFormat::ThreadsSpidDefault
        }
    } else if cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
        || cli.true_command_name
        || cli.env_after_command
        || cli.show_numeric_uid_wchan
        || cli.s_bsd_personality
        || !cli.sort_keys.is_empty()
    {
        PsFormat::BsdShort
    } else {
        PsFormat::Default
    };
    render(fmt, rows);
}

pub use layout::Formatter;

pub fn tty_display(name: &Option<String>) -> String {
    match name {
        Some(s) => {
            if let Some(rest) = s.strip_prefix("/dev/") { rest.to_string() } else { s.clone() }
        }
        None => "?".to_string(),
    }
}

fn resolve_cmd(st: &libproc::PidsStack) -> String {
    match st.comm.clone() {
        Some(s) => s,
        None => match st.cmdline.as_ref().and_then(|v| v.first()) { Some(s) => s.clone(), None => "?".to_string() },
    }
}

fn resolve_cmd_full(cli: &parser::Cli, st: &libproc::PidsStack, cmd: &str) -> Option<String> {
    let mut cmd_full = if (cli.bsd_long_personality
        || cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
        || cli.env_after_command
        || cli.show_numeric_uid_wchan
        || cli.cumulative_s
        || !cli.sort_keys.is_empty())
        && !cli.true_command_name
    {
        match st.cmdline.as_ref() {
            Some(v) if !v.is_empty() => {
                let mut c = v.join(" ");
                if let Some(stat) = st.stat.as_ref() { if stat.starts_with('Z') { c.push_str(" <defunct>"); } }
                Some(c)
            }
            _ => {
                let mut base = st.comm.clone().unwrap_or_else(|| "?".to_string());
                if let Some(stat) = st.stat.as_deref() {
                    if let Some(idx) = base.find(" <defunct>") {
                        let name_only = base[..idx].to_string();
                        base = format!("[{}] <defunct>", name_only);
                    } else if stat.starts_with('Z') {
                        base = format!("[{}] <defunct>", base);
                    } else {
                        base = format!("[{}]", base);
                    }
                } else {
                    base = format!("[{}]", base);
                }
                Some(base)
            }
        }
    } else { None };
    if cli.env_after_command {
        let envs = libproc::read_proc_environ(st.pid).unwrap_or_default();
        if !envs.is_empty() {
            let base = cmd_full.clone().unwrap_or_else(|| cmd.to_string());
            let env_str = envs.join(" ");
            cmd_full = Some(format!("{} {}", base, env_str));
        } else if cmd_full.is_none() { cmd_full = Some(cmd.to_string()); }
    }
    cmd_full
}

fn compute_time(cli: &parser::Cli, st: &libproc::PidsStack) -> String {
    if cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
        || cli.s_bsd_personality
    {
        let ut = st.utime_ticks.unwrap_or(0);
        let stt = st.stime_ticks.unwrap_or(0);
        let cut = if cli.cumulative_s { st.cutime_ticks.unwrap_or(0) } else { 0 };
        let cst = if cli.cumulative_s { st.cstime_ticks.unwrap_or(0) } else { 0 };
        let hz = libproc::hz();
        let secs = (((ut.saturating_add(stt).saturating_add(cut).saturating_add(cst)) as f64) / hz).floor() as u64;
        let mins = secs / 60;
        format!("{}:{:02}", mins, secs % 60)
    } else {
        st.time_fmt.clone().unwrap_or_else(|| "00:00:00".to_string())
    }
}

fn compute_pcpu(cli: &parser::Cli, st: &libproc::PidsStack) -> Option<i32> {
    if !cli.opt_long_l { return None; }
    if let (Some(ut), Some(stt), Some(starts)) = (st.utime_ticks, st.stime_ticks, st.starttime_ticks) {
        if let Some(uptime) = libproc::uptime_secs() {
            let hz = libproc::hz();
            let elapsed = uptime - (starts as f64 / hz);
            if elapsed >= 2.0 {
                let cpu_secs = (ut.saturating_add(stt) as f64) / hz;
                let pct = ((cpu_secs / elapsed) * 100.0).round() as i32;
                return Some(pct.clamp(0, 99));
            } else { return Some(0); }
        } else { return Some(0); }
    }
    None
}

fn compute_thread_time(cli: &parser::Cli, tst: &libproc::PidsStack) -> String {
    if cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
    {
        let ut = tst.utime_ticks.unwrap_or(0);
        let stt = tst.stime_ticks.unwrap_or(0);
        let hz = libproc::hz();
        let secs = ((ut.saturating_add(stt) as f64) / hz).floor() as u64;
        let mins = secs / 60;
        format!("{}:{:02}", mins, secs % 60)
    } else {
        tst.time_fmt.clone().unwrap_or_else(|| "00:00:00".to_string())
    }
}

pub fn build_row(cli: &parser::Cli, st: &libproc::PidsStack) -> Row {
    let pid = st.pid;
    let time = compute_time(cli, st);
    let c_pcpu = compute_pcpu(cli, st);
    let sz_pages = st.vsize_bytes.map(|b| (b as usize / libproc::pagesize()) as u64);
    let vsz_kib = st.vsize_bytes.map(|b| b / 1024);
    let rss_kib = match libproc::read_proc_statm(pid) {
        Ok(s) => {
            let mut parts = s.split_whitespace();
            let _size_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
            let resident_pages = parts.next().and_then(|x| x.parse::<u64>().ok());
            resident_pages.map(|rp| ((rp as usize * libproc::pagesize()) / 1024) as u64)
        }
        Err(_) => None,
    };
    let wchan = st.wchan.clone();
    let state_char = st.state_char;
    let cmd = resolve_cmd(st);
    let cmd_full = resolve_cmd_full(cli, st, &cmd);
    let cls = if cli.opt_long_l && cli.opt_c_sched { libproc::sched_class_code(pid) } else { None };
    Row {
        pid,
        lwp: st.lwp,
        nlwp: st.nlwp,
        pri: st.pri,
        ni: st.ni,
        cls,
        flags: st.flags,
        state_char,
        uid: st.euid,
        ppid: st.ppid,
        c_pcpu,
        addr: Some("-".to_string()),
        sz_pages,
        vsz_kib,
        rss_kib,
        wchan,
        tty: tty_display(&st.tty_name),
        stat: st.stat.clone(),
        time,
        cmd,
        cmd_full,
        is_thread: false,
    }
}

pub fn build_thread_row(cli: &parser::Cli, pid: i32, tst: &libproc::PidsStack) -> Row {
    let time = compute_thread_time(cli, tst);
    let cmd2 = "-".to_string();
    let mut cmd_full2 = if (cli.a_positional
        || cli.r_positional
        || cli.t_positional
        || cli.x_positional
        || cli.p_blank_list
        || cli.ppid_blank_list
        || cli.q_bsd_personality
        || cli.q_blank_list
        || cli.sid_blank_list
        || cli.t_bsd_personality
        || cli.tty_blank_list
        || cli.u_bsd_personality
        || cli.user_blank_list
        || cli.h_threads
        || cli.env_after_command
        || !cli.sort_keys.is_empty())
        && !cli.true_command_name
    {
        match tst.cmdline.as_ref() {
            Some(v) if !v.is_empty() => {
                let mut c = v.join(" ");
                if let Some(stat) = tst.stat.as_ref() { if stat.starts_with('Z') { c.push_str(" <defunct>"); } }
                Some(c)
            }
            _ => {
                let mut base = tst.comm.clone().unwrap_or_else(|| "?".to_string());
                if let Some(stat) = tst.stat.as_deref() {
                    if let Some(idx) = base.find(" <defunct>") {
                        let name_only = base[..idx].to_string();
                        base = format!("[{}] <defunct>", name_only);
                    } else if stat.starts_with('Z') {
                        base = format!("[{}] <defunct>", base);
                    } else {
                        base = format!("[{}]", base);
                    }
                } else { base = format!("[{}]", base); }
                Some(base)
            }
        }
    } else { None };
    if cli.env_after_command {
        let envs = libproc::read_proc_environ(pid).unwrap_or_default();
        if !envs.is_empty() {
            let base = cmd_full2.clone().unwrap_or_else(|| cmd2.clone());
            let env_str = envs.join(" ");
            cmd_full2 = Some(format!("{} {}", base, env_str));
        } else if cmd_full2.is_none() { cmd_full2 = Some(cmd2.clone()); }
    }
    Row {
        pid,
        lwp: tst.lwp,
        nlwp: tst.nlwp,
        pri: tst.pri,
        ni: tst.ni,
        cls: None,
        flags: tst.flags,
        state_char: tst.state_char,
        uid: tst.euid,
        ppid: tst.ppid,
        c_pcpu: None,
        addr: Some("-".to_string()),
        sz_pages: None,
        vsz_kib: None,
        rss_kib: None,
        wchan: None,
        tty: "-".to_string(),
        stat: tst.stat.clone(),
        time,
        cmd: cmd2,
        cmd_full: cmd_full2,
        is_thread: true,
    }
}