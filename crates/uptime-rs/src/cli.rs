use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "uptime-rs", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help")]
    pub help: bool,
    #[arg(short = 'c', long = "container")]
    pub container: bool,
    #[arg(short = 'p', long = "pretty")]
    pub pretty: bool,
    #[arg(short = 'r', long = "raw")]
    pub raw: bool,
    #[arg(short = 's', long = "since")]
    pub since: bool,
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
        " -c, --container show container uptime",
        " -p, --pretty   show uptime in pretty format",
        " -r, --raw      show uptime values in raw format",
        " -s, --since    system up since",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see uptime(1).",
    ];
    for l in lines { println!("{}", l); }
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}