use clap::Parser;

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
    #[arg(short = 'N', long = "deselect")]
    pub deselect: bool,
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
    // Enable thread mode for -L
    if c.threads_l {
        c.l_threads = true;
    }
    let mut i = 0usize;
    while i < raw.len() {
        if raw[i] == "-p" || raw[i] == "--pid" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.p_blank_list = true;
            }
            continue;
        }
        if raw[i] == "--ppid" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.ppid_blank_list = true;
            }
            continue;
        }
        if raw[i] == "-s" || raw[i] == "--sid" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                for part in raw[i].split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    if let Ok(n) = part.parse::<i32>() {
                        c.by_sid.push(n);
                    }
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.sid_blank_list = true;
            }
            continue;
        }
        if raw[i] == "-u" || raw[i] == "--user" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                for part in raw[i].split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    c.by_euid.push(part.to_string());
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.user_blank_list = true;
            }
            continue;
        }
        if raw[i] == "-U" || raw[i] == "--User" {
            i += 1;
            while i < raw.len() && !raw[i].starts_with('-') {
                for part in raw[i].split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    c.by_ruid.push(part.to_string());
                }
                i += 1;
            }
            continue;
        }
        if raw[i] == "-t" || raw[i] == "--tty" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.tty_blank_list = true;
            }
            continue;
        }
        if raw[i] == "-q" || raw[i] == "--quick-pid" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            while i < raw.len() && !raw[i].starts_with('-') {
                if raw[i].contains(',') {
                    any_comma = true;
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.q_blank_list = true;
            }
            c.q_used_count += 1;
            continue;
        }
        i += 1;
    }
    let mut i = 0usize;
    while i < c.extras.len() {
        let s = &c.extras[i];
        let only_flags = s.chars().all(|ch| {
            ch == 'a'
                || ch == 'r'
                || ch == 'T'
                || ch == 'x'
                || ch == 'c'
                || ch == 'e'
                || ch == 'n'
                || ch == 'S'
        });
        if only_flags {
            for ch in s.chars() {
                if ch == 'a' {
                    c.a_positional = true;
                }
                if ch == 'r' {
                    c.r_positional = true;
                }
                if ch == 'T' {
                    c.t_positional = true;
                }
                if ch == 'x' {
                    c.x_positional = true;
                }
                if ch == 'c' {
                    c.true_command_name = true;
                }
                if ch == 'e' {
                    c.env_after_command = true;
                }
                if ch == 'n' {
                    c.show_numeric_uid_wchan = true;
                }
                if ch == 'S' {
                    c.cumulative_s = true;
                    c.s_bsd_personality = true;
                }
            }
            i += 1;
            continue;
        }
        // BSD 'k' sort option: supports both 'k' followed by keys and 'k<keys>'
        if s == "k" {
            i += 1;
            while i < c.extras.len() {
                let t = &c.extras[i];
                let is_flags = t.chars().all(|ch| {
                    ch == 'a'
                        || ch == 'r'
                        || ch == 'T'
                        || ch == 'x'
                        || ch == 'c'
                        || ch == 'e'
                        || ch == 'H'
                        || ch == 'm'
                        || ch == 'l'
                        || ch == 'p'
                        || ch == 'q'
                        || ch == 't'
                        || ch == 'U'
                });
                if is_flags {
                    break;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    c.sort_keys.push(part.to_string());
                }
                i += 1;
            }
            continue;
        }
        if s.starts_with('k') && s.len() > 1 {
            let rest = &s[1..];
            for part in rest.split(',') {
                if part.is_empty() {
                    continue;
                }
                c.sort_keys.push(part.to_string());
            }
            i += 1;
            continue;
        }
        if s == "a" {
            c.a_positional = true;
            i += 1;
            continue;
        }
        if s == "r" {
            c.r_positional = true;
            i += 1;
            continue;
        }
        if s == "T" {
            c.t_positional = true;
            i += 1;
            continue;
        }
        if s == "x" {
            c.x_positional = true;
            i += 1;
            continue;
        }
        if s == "c" {
            c.true_command_name = true;
            i += 1;
            continue;
        }
        if s == "e" {
            c.env_after_command = true;
            i += 1;
            continue;
        }
        if s == "n" {
            c.show_numeric_uid_wchan = true;
            i += 1;
            continue;
        }
        if s == "L" {
            c.show_format_specifiers = true;
            i += 1;
            continue;
        }
        if s == "p" {
            i += 1;
            c.p_blank_list = true;
            while i < c.extras.len() {
                let t = &c.extras[i];
                if t.chars().all(|ch| ch.is_ascii_alphabetic()) {
                    break;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    if let Ok(n) = part.parse::<i32>() {
                        c.by_pid.push(n);
                    }
                }
                i += 1;
            }
            continue;
        }
        if s == "q" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            c.q_used_count += 1;
            c.q_bsd_personality = true;
            while i < c.extras.len() {
                let t = &c.extras[i];
                if t.chars().all(|ch| ch.is_ascii_alphabetic()) {
                    break;
                }
                if t.contains(',') {
                    any_comma = true;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    if let Ok(n) = part.parse::<i32>() {
                        c.quick_pid.push(n);
                        count += 1;
                    }
                }
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.q_blank_list = true;
            }
            continue;
        }
        if s == "t" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            c.t_bsd_personality = true;
            while i < c.extras.len() {
                let t = &c.extras[i];
                if t.chars().all(|ch| ch.is_ascii_alphabetic()) {
                    break;
                }
                if t.contains(',') {
                    any_comma = true;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    let norm = if let Some(rest) = part.strip_prefix("/dev/") {
                        rest.to_string()
                    } else {
                        part.to_string()
                    };
                    c.by_tty.push(norm);
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.tty_blank_list = true;
            }
            continue;
        }
        if s == "U" {
            i += 1;
            let mut count = 0usize;
            let mut any_comma = false;
            c.u_bsd_personality = true;
            while i < c.extras.len() {
                let t = &c.extras[i];
                let is_flags = t.chars().all(|ch| {
                    ch == 'a'
                        || ch == 'r'
                        || ch == 'T'
                        || ch == 'x'
                        || ch == 'p'
                        || ch == 'q'
                        || ch == 't'
                        || ch == 'U'
                });
                if is_flags {
                    break;
                }
                if t.contains(',') {
                    any_comma = true;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    c.by_euid.push(part.to_string());
                }
                count += 1;
                i += 1;
            }
            if count >= 2 && !any_comma {
                c.user_blank_list = true;
            }
            continue;
        }
        if s == "H" {
            c.h_threads = true;
            i += 1;
            continue;
        }
        if s == "S" {
            c.cumulative_s = true;
            c.s_bsd_personality = true;
            i += 1;
            continue;
        }
        if s == "l" {
            c.bsd_long_personality = true;
            i += 1;
            continue;
        }
        if s == "m" {
            c.threads_m = true;
            i += 1;
            continue;
        }
        if s.chars().all(|ch| ch.is_ascii_alphabetic()) {
            let known = s.chars().all(|ch| {
                ch == 'a'
                    || ch == 'r'
                    || ch == 'T'
                    || ch == 'x'
                    || ch == 'c'
                    || ch == 'e'
                    || ch == 'n'
                    || ch == 'S'
                    || ch == 'p'
                    || ch == 'q'
                    || ch == 't'
                    || ch == 'U'
                    || ch == 'H'
                    || ch == 'm'
                    || ch == 'l'
            });
            if !known {
                c.unsupported_bsd = true;
            }
        }
        i += 1;
    }
    if c.bsd_long_personality {
        c.opt_long_l = true;
    }
    c
}

fn print_lines(lines: &[&str], stderr: bool) {
    if stderr {
        for l in lines { eprintln!("{}", l); }
    } else {
        for l in lines { println!("{}", l); }
    }
}

pub fn print_upstream_help() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        " Try 'ps --help <simple|list|output|threads|misc|all>'",
        "  or 'ps --help <s|l|o|t|m|a>'",
        " for additional help text.",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_upstream_help_stderr() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        " Try 'ps --help <simple|list|output|threads|misc|all>'",
        "  or 'ps --help <s|l|o|t|m|a>'",
        " for additional help text.",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, true);
}

pub fn print_help_simple() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Basic options:",
        " -A, -e               all processes",
        " -a                   all with tty, except session leaders",
        "  a                   all with tty, including other users",
        " -d                   all except session leaders",
        " -N, --deselect       negate selection",
        "  r                   only running processes",
        "  T                   all processes on this terminal",
        "  x                   processes without controlling ttys",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_help_list() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Selection by list:",
        " -C <command>         command name",
        " -G, --Group <GID>    real group id or name",
        " -g, --group <group>  session or effective group name",
        " -p, p, --pid <PID>   process id",
        "        --ppid <PID>  parent process id",
        " -q, q, --quick-pid <PID>",
        "                      process id (quick mode)",
        " -s, --sid <session>  session id",
        " -t, t, --tty <tty>   terminal",
        " -u, U, --user <UID>  effective user id or name",
        " -U, --User <UID>     real user id or name",
        "",
        "  The selection options take as their argument either:",
        "    a comma-separated list e.g. '-u root,nobody' or",
        "    a blank-separated list e.g. '-p 123 4567'",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_help_output() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Output formats:",
        " -D <format>          date format for lstart",
        " -F                   extra full",
        " -f                   full-format, including command lines",
        "  f, --forest         ascii art process tree",
        " -H                   show process hierarchy",
        " -j                   jobs format",
        "  j                   BSD job control format",
        " -l                   long format",
        "  l                   BSD long format",
        " -M, Z                add security data (for SELinux)",
        " -O <format>          preloaded with default columns",
        "  O <format>          as -O, with BSD personality",
        " -o, o, --format <format>",
        "                      user-defined format",
        "  -P                  add psr column",
        "  s                   signal format",
        "  u                   user-oriented format",
        "  v                   virtual memory format",
        "  X                   register format",
        " -y                   do not show flags, show rss vs. addr (used with -l)",
        "     --context        display security context (for SELinux)",
        "     --headers        repeat header lines, one per page",
        "     --no-headers     do not print header at all",
        "     --cols, --columns, --width <num>",
        "                      set screen width",
        "     --rows, --lines <num>",
        "                      set screen height",
        "     --signames       display signal masks using signal names",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_help_threads() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Show threads:",
        "  H                   as if they were processes",
        " -L                   possibly with LWP and NLWP columns",
        " -m, m                after processes",
        " -T                   possibly with SPID column",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_help_misc() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Miscellaneous options:",
        " -c                   show scheduling class with -l option",
        "  c                   show true command name",
        "  e                   show the environment after command",
        "  k,    --sort        specify sort order as: [+|-]key[,[+|-]key[,...]]",
        "  L                   show format specifiers",
        "  n                   display numeric uid and wchan",
        "  S,    --cumulative  include some dead child process data",
        " -y                   do not show flags, show rss (only with -l)",
        " -V, V, --version     display version information and exit",
        " -w, w                unlimited output width",
        "",
        "        --help <simple|list|output|threads|misc|all>",
        "                      display help and exit",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_help_all() {
    let lines = [
        "",
        "Usage:",
        " ps [options]",
        "",
        "Basic options:",
        " -A, -e               all processes",
        " -a                   all with tty, except session leaders",
        "  a                   all with tty, including other users",
        " -d                   all except session leaders",
        " -N, --deselect       negate selection",
        "  r                   only running processes",
        "  T                   all processes on this terminal",
        "  x                   processes without controlling ttys",
        "",
        "Selection by list:",
        " -C <command>         command name",
        " -G, --Group <GID>    real group id or name",
        " -g, --group <group>  session or effective group name",
        " -p, p, --pid <PID>   process id",
        "        --ppid <PID>  parent process id",
        " -q, q, --quick-pid <PID>",
        "                      process id (quick mode)",
        " -s, --sid <session>  session id",
        " -t, t, --tty <tty>   terminal",
        " -u, U, --user <UID>  effective user id or name",
        " -U, --User <UID>     real user id or name",
        "",
        "  The selection options take as their argument either:",
        "    a comma-separated list e.g. '-u root,nobody' or",
        "    a blank-separated list e.g. '-p 123 4567'",
        "",
        "Output formats:",
        " -D <format>          date format for lstart",
        " -F                   extra full",
        " -f                   full-format, including command lines",
        "  f, --forest         ascii art process tree",
        " -H                   show process hierarchy",
        " -j                   jobs format",
        "  j                   BSD job control format",
        " -l                   long format",
        "  l                   BSD long format",
        " -M, Z                add security data (for SELinux)",
        " -O <format>          preloaded with default columns",
        "  O <format>          as -O, with BSD personality",
        " -o, o, --format <format>",
        "                      user-defined format",
        "  -P                  add psr column",
        "  s                   signal format",
        "  u                   user-oriented format",
        "  v                   virtual memory format",
        "  X                   register format",
        " -y                   do not show flags, show rss vs. addr (used with -l)",
        "     --context        display security context (for SELinux)",
        "     --headers        repeat header lines, one per page",
        "     --no-headers     do not print header at all",
        "     --cols, --columns, --width <num>",
        "                      set screen width",
        "     --rows, --lines <num>",
        "                      set screen height",
        "     --signames       display signal masks using signal names",
        "",
        "Show threads:",
        "  H                   as if they were processes",
        " -L                   possibly with LWP and NLWP columns",
        " -m, m                after processes",
        " -T                   possibly with SPID column",
        "",
        "Miscellaneous options:",
        " -c                   show scheduling class with -l option",
        "  c                   show true command name",
        "  e                   show the environment after command",
        "  k,    --sort        specify sort order as: [+|-]key[,[+|-]key[,...]]",
        "  L                   show format specifiers",
        "  n                   display numeric uid and wchan",
        "  S,    --cumulative  include some dead child process data",
        " -y                   do not show flags, show rss (only with -l)",
        " -V, V, --version     display version information and exit",
        " -w, w                unlimited output width",
        "",
        "        --help <simple|list|output|threads|misc|all>",
        "                      display help and exit",
        "",
        "For more details see ps(1).",
    ];
    print_lines(&lines, false);
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

pub fn print_format_specifiers() {
    let pairs = [
        ("%cpu", "%CPU"),
        ("%mem", "%MEM"),
        ("_left", "LLLLLLLL"),
        ("_left2", "L2L2L2L2"),
        ("_right", "RRRRRRRR"),
        ("_right2", "R2R2R2R2"),
        ("_unlimited", "U"),
        ("_unlimited2", "U2"),
        ("ag_id", "AGID"),
        ("ag_nice", "AGNI"),
        ("args", "COMMAND"),
        ("atime", "TIME"),
        ("blocked", "BLOCKED"),
        ("bsdstart", "START"),
        ("bsdtime", "TIME"),
        ("c", "C"),
        ("caught", "CAUGHT"),
        ("cgname", "CGNAME"),
        ("cgroup", "CGROUP"),
        ("cgroupns", "CGROUPNS"),
        ("class", "CLS"),
        ("cls", "CLS"),
        ("cmd", "CMD"),
        ("comm", "COMMAND"),
        ("command", "COMMAND"),
        ("context", "CONTEXT"),
        ("cp", "CP"),
        ("cpuid", "CPUID"),
        ("cputime", "TIME"),
        ("cputimes", "TIME"),
        ("cuc", "%CUC"),
        ("cuu", "%CUU"),
        ("docker", "DOCKER"),
        ("drs", "DRS"),
        ("dsiz", "DSIZ"),
        ("egid", "EGID"),
        ("egroup", "EGROUP"),
        ("eip", "EIP"),
        ("environ", "ENVIRONM"),
        ("esp", "ESP"),
        ("etime", "ELAPSED"),
        ("etimes", "ELAPSED"),
        ("euid", "EUID"),
        ("euser", "EUSER"),
        ("exe", "EXE"),
        ("f", "F"),
        ("fds", "FDS"),
        ("fgid", "FGID"),
        ("fgroup", "FGROUP"),
        ("flag", "F"),
        ("flags", "F"),
        ("fname", "COMMAND"),
        ("fsgid", "FSGID"),
        ("fsgroup", "FSGROUP"),
        ("fsuid", "FSUID"),
        ("fsuser", "FSUSER"),
        ("fuid", "FUID"),
        ("fuser", "FUSER"),
        ("gid", "GID"),
        ("group", "GROUP"),
        ("htprv", "HTPRV"),
        ("htshr", "HTSHR"),
        ("ignored", "IGNORED"),
        ("intpri", "PRI"),
        ("ipcns", "IPCNS"),
        ("label", "LABEL"),
        ("lastcpu", "C"),
        ("lim", "LIM"),
        ("longtname", "TTY"),
        ("lsession", "SESSION"),
        ("lstart", "STARTED"),
        ("luid", "LUID"),
        ("lwp", "LWP"),
        ("lxc", "LXC"),
        ("m_drs", "DRS"),
        ("m_size", "SIZE"),
        ("m_trs", "TRS"),
        ("machine", "MACHINE"),
        ("maj_flt", "MAJFL"),
        ("majflt", "MAJFLT"),
        ("min_flt", "MINFL"),
        ("minflt", "MINFLT"),
        ("mntns", "MNTNS"),
        ("netns", "NETNS"),
        ("ni", "NI"),
        ("nice", "NI"),
        ("nlwp", "NLWP"),
        ("numa", "NUMA"),
        ("oom", "OOM"),
        ("oomadj", "OOMADJ"),
        ("opri", "PRI"),
        ("ouid", "OWNER"),
        ("pagein", "PAGEIN"),
        ("pcap", "PCAP"),
        ("pcaps", "PCAPS"),
        ("pcpu", "%CPU"),
        ("pending", "PENDING"),
        ("pgid", "PGID"),
        ("pgrp", "PGRP"),
        ("pid", "PID"),
        ("pidns", "PIDNS"),
        ("pmem", "%MEM"),
        ("policy", "POL"),
        ("ppid", "PPID"),
        ("pri", "PRI"),
        ("pri_api", "API"),
        ("pri_bar", "BAR"),
        ("pri_baz", "BAZ"),
        ("pri_foo", "FOO"),
        ("priority", "PRI"),
        ("psr", "PSR"),
        ("pss", "PSS"),
        ("rbytes", "RBYTES"),
        ("rchars", "RCHARS"),
        ("rgid", "RGID"),
        ("rgroup", "RGROUP"),
        ("rops", "ROPS"),
        ("rss", "RSS"),
        ("rssize", "RSS"),
        ("rsz", "RSZ"),
        ("rtprio", "RTPRIO"),
        ("ruid", "RUID"),
        ("ruser", "RUSER"),
        ("s", "S"),
        ("sched", "SCH"),
        ("seat", "SEAT"),
        ("sess", "SESS"),
        ("session", "SESS"),
        ("sgi_p", "P"),
        ("sgi_rss", "RSS"),
        ("sgid", "SGID"),
        ("sgroup", "SGROUP"),
        ("sid", "SID"),
        ("sig", "PENDING"),
        ("sig_block", "BLOCKED"),
        ("sig_catch", "CATCHED"),
        ("sig_ignore", "IGNORED"),
        ("sig_pend", "SIGNAL"),
        ("sigcatch", "CAUGHT"),
        ("sigignore", "IGNORED"),
        ("sigmask", "BLOCKED"),
        ("size", "SIZE"),
        ("slice", "SLICE"),
        ("spid", "SPID"),
        ("stackp", "STACKP"),
        ("start", "STARTED"),
        ("start_stack", "STACKP"),
        ("start_time", "START"),
        ("stat", "STAT"),
        ("state", "S"),
        ("stime", "STIME"),
        ("suid", "SUID"),
        ("supgid", "SUPGID"),
        ("supgrp", "SUPGRP"),
        ("suser", "SUSER"),
        ("svgid", "SVGID"),
        ("svgroup", "SVGROUP"),
        ("svuid", "SVUID"),
        ("svuser", "SVUSER"),
        ("sz", "SZ"),
        ("tgid", "TGID"),
        ("thcount", "THCNT"),
        ("tid", "TID"),
        ("time", "TIME"),
        ("timens", "TIMENS"),
        ("times", "TIME"),
        ("tname", "TTY"),
        ("tpgid", "TPGID"),
        ("trs", "TRS"),
        ("trss", "TRSS"),
        ("tsig", "PENDING"),
        ("tsiz", "TSIZ"),
        ("tt", "TT"),
        ("tty", "TT"),
        ("tty4", "TTY"),
        ("tty8", "TTY"),
        ("ucmd", "CMD"),
        ("ucomm", "COMMAND"),
        ("uid", "UID"),
        ("uid_hack", "UID"),
        ("uname", "USER"),
        ("unit", "UNIT"),
        ("user", "USER"),
        ("userns", "USERNS"),
        ("uss", "USS"),
        ("util", "C"),
        ("utsns", "UTSNS"),
        ("uunit", "UUNIT"),
        ("vsize", "VSZ"),
        ("vsz", "VSZ"),
        ("wbytes", "WBYTES"),
        ("wcbytes", "WCBYTES"),
        ("wchan", "WCHAN"),
        ("wchars", "WCHARS"),
        ("wname", "WCHAN"),
        ("wops", "WOPS"),
        ("zone", "ZONE"),
    ];
    for (code, header) in pairs.iter() {
        println!("{:<12} {:<8}", code, header);
    }
}
