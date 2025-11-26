//! 帮助信息和版本信息

/// 打印帮助信息
pub fn print_help(section: Option<&str>) {
    match section {
        Some("simple") | Some("s") => print_help_simple(),
        Some("list") | Some("l") => print_help_list(),
        Some("output") | Some("o") => print_help_output(),
        Some("threads") | Some("t") => print_help_threads(),
        Some("misc") | Some("m") => print_help_misc(),
        Some("all") | Some("a") => print_help_all(),
        _ => print_help_default(),
    }
}

fn print_help_default() {
    println!("Usage: ps [options]");
    println!();
    println!("Try 'ps --help <simple|list|output|threads|misc|all>'");
    println!("  or 'ps --help <s|l|o|t|m|a>'");
    println!("for additional help text.");
    println!();
    println!("For more details see ps(1).");
}

fn print_help_simple() {
    println!("Usage:");
    println!("  ps [options]");
    println!();
    println!("Basic options:");
    println!("  -A, -e               all processes");
    println!("  -a                   all with tty, except session leaders");
    println!("  a                    all with tty, including other users");
    println!("  -d                   all except session leaders");
    println!("  -N, --deselect       negate selection");
    println!("  r                    only running processes");
    println!("  T                    all processes on this terminal");
    println!("  x                    processes without controlling ttys");
}

fn print_help_list() {
    println!("Selection by list:");
    println!("  -C <command>         command name");
    println!("  -G, --Group <GID>    real group id or name");
    println!("  -g, --group <group>  session or effective group name");
    println!("  -p, p, --pid <PID>   process id");
    println!("      --ppid <PID>     parent process id");
    println!("  -q, q, --quick-pid <PID>");
    println!("                       process id (quick mode)");
    println!("  -s, --sid <session>  session id");
    println!("  -t, t, --tty <tty>   terminal");
    println!("  -u, U, --user <UID>  effective user id or name");
    println!("  -U, --User <UID>     real user id or name");
}

fn print_help_output() {
    println!("Output formats:");
    println!("  -F                   extra full");
    println!("  -f                   full-format, including command lines");
    println!("  f, --forest          ascii art process tree");
    println!("  -H                   show process hierarchy");
    println!("  -j                   jobs format");
    println!("  j                    BSD job control format");
    println!("  -l                   long format");
    println!("  l                    BSD long format");
    println!("  -M, Z                add security data (for SELinux)");
    println!("  -O <format>          preloaded with default columns");
    println!("  O <format>           as -O, with BSD personality");
    println!("  -o, o, --format <format>");
    println!("                       user-defined format");
    println!("  s                    signal format");
    println!("  u                    user-oriented format");
    println!("  v                    virtual memory format");
    println!("  X                    register format");
    println!("  -y                   do not show flags, show rss vs. addr (used with -l)");
    println!("  --context            display security context (for SELinux)");
    println!("  --headers            repeat header lines, one per page");
    println!("  --no-headers         do not print header at all");
    println!("  --cols, --columns, --width <num>");
    println!("                       set screen width");
    println!("  --rows, --lines <num>");
    println!("                       set screen height");
}

fn print_help_threads() {
    println!("Show threads:");
    println!("  H                    as if they were processes");
    println!("  -L                   possibly with LWP and NLWP columns");
    println!("  -m, m                after processes");
    println!("  -T                   possibly with SPID column");
}

fn print_help_misc() {
    println!("Miscellaneous options:");
    println!("  -c                   show scheduling class with -l option");
    println!("  c                    show true command name");
    println!("  e                    show the environment after command");
    println!("  k,    --sort         specify sort order as: [+|-]key[,[+|-]key[,...]]");
    println!("  L                    show format specifiers");
    println!("  n                    display numeric uid and wchan");
    println!("  S,    --cumulative   include some dead child process data");
    println!("  -y                   do not show flags, show rss (only with -l)");
    println!("  -V, V, --version     display version information and exit");
    println!("  -w, w                unlimited output width");
    println!();
    println!("        --help <simple|list|output|threads|misc|all|<topic>>");
    println!("                       display help and exit");
}

fn print_help_all() {
    print_help_simple();
    println!();
    print_help_list();
    println!();
    print_help_output();
    println!();
    print_help_threads();
    println!();
    print_help_misc();
}

/// 打印版本信息
pub fn print_version() {
    println!("ps from procps-ng {}", env!("CARGO_PKG_VERSION"));
}

/// 打印格式说明符
pub fn print_format_specifiers() {
    println!("Format specifiers:");
    println!();
    println!("CODE   HEADER    DESCRIPTION");
    println!("%cpu   %CPU      cpu utilization");
    println!("%mem   %MEM      physical memory");
    println!("args   COMMAND   command with all arguments");
    println!("cmd    CMD       see args");
    println!("comm   COMMAND   command name only");
    println!("etime  ELAPSED   elapsed time since the process was started");
    println!("pid    PID       process ID");
    println!("ppid   PPID      parent process ID");
    println!("pri    PRI       priority");
    println!("rss    RSS       resident set size");
    println!("s      S         single-character process state");
    println!("stat   STAT      multi-character process state");
    println!("time   TIME      cumulative CPU time");
    println!("tty    TT        controlling terminal");
    println!("uid    UID       user ID");
    println!("user   USER      user name");
    println!("vsz    VSZ       virtual memory size");
    println!();
    println!("For more details see ps(1).");
}
