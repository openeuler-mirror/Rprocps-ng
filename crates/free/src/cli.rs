use clap::{ArgGroup, Parser};

#[derive(Clone, Debug, Parser)]
#[command(name = "free", disable_help_flag = true, disable_version_flag = true)]
#[command(group(ArgGroup::new("unit").multiple(false)))]
pub struct Cli {
    #[arg(short = 'b', long = "bytes", group = "unit")]
    pub bytes: bool,
    #[arg(short = 'k', long = "kibi", group = "unit")]
    pub kibi: bool,
    #[arg(short = 'm', long = "mebi", group = "unit")]
    pub mebi: bool,
    #[arg(short = 'g', long = "gibi", group = "unit")]
    pub gibi: bool,
    #[arg(long = "kilo", group = "unit")]
    pub kilo: bool,
    #[arg(long = "mega", group = "unit")]
    pub mega: bool,
    #[arg(long = "giga", group = "unit")]
    pub giga: bool,
    #[arg(long = "tera", group = "unit")]
    pub tera: bool,
    #[arg(long = "peta", group = "unit")]
    pub peta: bool,
    #[arg(long = "tebi", group = "unit")]
    pub tebi: bool,
    #[arg(long = "pebi", group = "unit")]
    pub pebi: bool,
    #[arg(long = "si")]
    pub si: bool,
    #[arg(short = 'h', long = "human")]
    pub human_readable: bool,
    #[arg(short = 'w', long = "wide")]
    pub wide: bool,
    #[arg(short = 't', long = "total")]
    pub total: bool,
    #[arg(short = 'l', long = "lohi")]
    pub lohi: bool,
    #[arg(short = 'v', long = "committed")]
    pub committed: bool,
    #[arg(short = 'L', long = "line")]
    pub line: bool,
    #[arg(
        short = 's',
        long = "seconds",
        allow_hyphen_values = true,
        allow_negative_numbers = true
    )]
    pub refresh_interval: Option<f64>,
    #[arg(
        short = 'c',
        long = "count",
        allow_hyphen_values = true,
        allow_negative_numbers = true
    )]
    pub count: Option<i64>,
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
        " free [options]",
        "",
        "Options:",
        " -b, --bytes         show output in bytes",
        "     --kilo          show output in kilobytes",
        "     --mega          show output in megabytes",
        "     --giga          show output in gigabytes",
        "     --tera          show output in terabytes",
        "     --peta          show output in petabytes",
        " -k, --kibi          show output in kibibytes",
        " -m, --mebi          show output in mebibytes",
        " -g, --gibi          show output in gibibytes",
        "     --tebi          show output in tebibytes",
        "     --pebi          show output in pebibytes",
        " -h, --human         show human-readable output",
        "     --si            use powers of 1000 not 1024",
        " -l, --lohi          show detailed low and high memory statistics",
        " -L, --line          show output on a single line",
        " -t, --total         show total for RAM + swap",
        " -v, --committed     show committed memory and commit limit",
        " -s N, --seconds N   repeat printing every N seconds",
        " -c N, --count N     repeat printing N times, then exit",
        " -w, --wide          wide output",
        "",
        "     --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see free(1).",
    ];
    for l in lines {
        println!("{}", l);
    }
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
