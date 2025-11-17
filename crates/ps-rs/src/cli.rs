use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "ps-rs", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help")]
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

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}