fn print_lines(lines: &[&str], stderr: bool) {
    if stderr {
        for l in lines {
            eprintln!("{}", l);
        }
    } else {
        for l in lines {
            println!("{}", l);
        }
    }
}

const HELP_USAGE_PREFIX: [&str; 4] = ["", "Usage:", " ps [options]", ""];

const HELP_MORE_DETAILS: &str = "For more details see ps(1).";

const HELP_BODY_UPSTREAM: &[&str] = &[
    " Try 'ps --help <simple|list|output|threads|misc|all>'",
    "  or 'ps --help <s|l|o|t|m|a>'",
    " for additional help text.",
    "",
];

const HELP_BODY_SIMPLE: &[&str] = &[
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
];

const HELP_BODY_SELECTION: &[&str] = &[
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
];

const HELP_BODY_SELECTION_HINT: &[&str] =
    &["Selection options may be used to choose which processes/threads are displayed."];

const HELP_BODY_OUTPUT: &[&str] = &[
    "Output formats:",
    " -o <format>          user-defined format",
    " -O <format>          predefined format",
    "  L                   show format specifiers",
    "",
];

const HELP_BODY_THREADS: &[&str] = &[
    "Show threads:",
    "  H                   as if they were processes",
    " -L                   possibly with LWP and NLWP columns",
    " -m, m                after processes",
    " -T                   possibly with SPID column",
    "",
];

const HELP_BODY_MISC: &[&str] = &[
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
];

pub fn print_upstream_help() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_UPSTREAM, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_upstream_help_stderr() {
    print_lines(&HELP_USAGE_PREFIX, true);
    print_lines(HELP_BODY_UPSTREAM, true);
    print_lines(&[HELP_MORE_DETAILS], true);
}

pub fn print_help_simple() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SIMPLE, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_list() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SELECTION, false);
    print_lines(HELP_BODY_SELECTION_HINT, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_output() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_OUTPUT, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_threads() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_THREADS, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_misc() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_MISC, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_all() {
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SIMPLE, false);
    print_lines(HELP_BODY_SELECTION, false);
    print_lines(HELP_BODY_SELECTION_HINT, false);
    print_lines(HELP_BODY_OUTPUT, false);
    print_lines(HELP_BODY_THREADS, false);
    print_lines(HELP_BODY_MISC, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

pub fn print_format_specifiers() {
    crate::format::specs::print_format_specifiers();
}
