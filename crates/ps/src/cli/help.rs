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
    const FORMAT_SPECIFIERS: &[(&str, &str)] = &[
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
    for (code, header) in FORMAT_SPECIFIERS.iter() {
        println!("{:<12} {:<8}", code, header);
    }
}
