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