pub mod common;
pub mod gnu_args;
pub mod bsd_extras;

use clap::Parser;

pub use gnu_args::parse_raw_args;
pub use bsd_extras::parse_bsd_tokens;

#[derive(Clone, Debug, Parser)]
#[command(name = "ps", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help", value_name = "section", num_args = 0..=1, default_missing_value = "UPSTREAM")]
    pub help: Option<String>,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
    #[arg(short = 'A')]
    pub all_a: bool,
    #[arg(short = 'e')]
    pub all_e: bool,
    #[arg(short = 'a')]
    pub opt_a: bool,
    #[arg(short = 'd')]
    pub opt_d: bool,
    #[clap(skip)]
    pub deselect: bool,
    #[arg(short = 'N')]
    pub deselect_short: bool,
    #[arg(long = "deselect")]
    pub deselect_long: bool,
    #[arg(
        short = 'C',
        value_name = "command",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_comm: Vec<String>,
    #[arg(
        short = 'G',
        long = "Group",
        value_name = "GID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_rgid: Vec<String>,
    #[arg(
        short = 'g',
        long = "group",
        value_name = "group",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_group: Vec<String>,
    #[arg(short = 'p', long = "pid", value_name = "PID", num_args = 1.., value_delimiter = ',')]
    pub by_pid: Vec<i32>,
    #[arg(long = "ppid", value_name = "PPID", num_args = 1.., value_delimiter = ',')]
    pub by_ppid: Vec<i32>,
    #[arg(short = 'q', long = "quick-pid", value_name = "PID", num_args = 1.., value_delimiter = ',')]
    pub quick_pid: Vec<i32>,
    #[arg(short = 's', long = "sid", value_name = "session", num_args = 1.., value_delimiter = ',')]
    pub by_sid: Vec<i32>,
    #[arg(
        short = 'u',
        long = "user",
        value_name = "UID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_euid: Vec<String>,
    #[arg(
        short = 'U',
        long = "User",
        value_name = "UID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_ruid: Vec<String>,
    #[arg(short = 't', long = "tty", value_name = "tty", num_args = 1.., value_delimiter = ',')]
    pub by_tty: Vec<String>,
    #[arg(
        short = 'k',
        long = "sort",
        value_name = "key",
        num_args = 1,
        value_delimiter = ',',
        allow_hyphen_values = true
    )]
    pub sort_keys: Vec<String>,
    #[arg()]
    pub extras: Vec<String>,
    #[clap(skip)]
    pub a_positional: bool,
    #[clap(skip)]
    pub r_positional: bool,
    #[clap(skip)]
    pub t_positional: bool,
    #[clap(skip)]
    pub x_positional: bool,
    #[clap(skip)]
    pub unsupported_bsd: bool,
    #[clap(skip)]
    pub p_blank_list: bool,
    #[clap(skip)]
    pub ppid_blank_list: bool,
    #[clap(skip)]
    pub q_blank_list: bool,
    #[clap(skip)]
    pub q_used_count: i32,
    #[clap(skip)]
    pub q_bsd_personality: bool,
    #[clap(skip)]
    pub sid_blank_list: bool,
    #[clap(skip)]
    pub tty_blank_list: bool,
    #[clap(skip)]
    pub t_bsd_personality: bool,
    #[clap(skip)]
    pub u_bsd_personality: bool,
    #[clap(skip)]
    pub h_threads: bool,
    #[arg(short = 'L')]
    pub threads_l: bool,
    #[clap(skip)]
    pub l_threads: bool,
    #[arg(short = 'm')]
    pub threads_m: bool,
    #[arg(short = 'T')]
    pub threads_t_cap: bool,
    #[clap(skip)]
    pub user_blank_list: bool,
    #[arg(short = 'l')]
    pub opt_long_l: bool,
    #[arg(short = 'c')]
    pub opt_c_sched: bool,
    #[clap(skip)]
    pub bsd_long_personality: bool,
    #[clap(skip)]
    pub true_command_name: bool,
    #[clap(skip)]
    pub env_after_command: bool,
    #[clap(skip)]
    pub show_format_specifiers: bool,
    #[clap(skip)]
    pub show_numeric_uid_wchan: bool,
    #[clap(skip)]
    pub s_bsd_personality: bool,
    #[arg(short = 'S', long = "cumulative")]
    pub cumulative_s: bool,
}

pub fn parse() -> Cli {
    let mut c = Cli::parse();
    let raw: Vec<String> = std::env::args().collect();
    c.deselect = c.deselect_short || c.deselect_long;
    if c.threads_l {
        c.l_threads = true;
    }
    parse_raw_args(&mut c, &raw);
    parse_bsd_tokens(&mut c);
    if c.bsd_long_personality {
        c.opt_long_l = true;
    }
    c
}