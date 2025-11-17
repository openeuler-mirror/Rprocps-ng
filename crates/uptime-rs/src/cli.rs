use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "uptime-rs", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(long = "help")]
    pub help: bool,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

pub fn parse() -> Cli {
    Cli::parse()
}

pub fn print_upstream_help() {
    let lines = [
        "",
        "Usage:",
        " uptime [options]",
        "",
        "Options:",
        "     --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see uptime(1).",
    ];
    for l in lines { println!("{}", l); }
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}