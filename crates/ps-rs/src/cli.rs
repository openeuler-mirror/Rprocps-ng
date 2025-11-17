use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "ps-rs", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help", value_name = "section", num_args = 0..=1, default_missing_value = "UPSTREAM")]
    pub help: Option<String>,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

pub fn parse() -> Cli { Cli::parse() }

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
    for l in lines { println!("{}", l); }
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
    for l in lines { println!("{}", l); }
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
    for l in lines { println!("{}", l); }
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}