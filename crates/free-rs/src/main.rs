use clap::{ArgGroup, Parser};

#[derive(Clone, Debug)]
enum Unit {
    Bytes,
    Kibi,
    Mebi,
    Gibi,
    Kilo,
    Mega,
    Giga,
    Tera,
    Peta,
}

#[derive(Clone, Debug, Parser)]
#[command(name = "free-rs", version, disable_help_flag = true)]
#[command(group(ArgGroup::new("unit").multiple(false)))]
struct Cli {
    #[arg(short = 'b', group = "unit")]
    bytes: bool,
    #[arg(short = 'k', group = "unit")]
    kibi: bool,
    #[arg(short = 'm', group = "unit")]
    mebi: bool,
    #[arg(short = 'g', group = "unit")]
    gibi: bool,
    #[arg(long = "kilo", group = "unit")]
    kilo: bool,
    #[arg(long = "mega", group = "unit")]
    mega: bool,
    #[arg(long = "giga", group = "unit")]
    giga: bool,
    #[arg(long = "tera", group = "unit")]
    tera: bool,
    #[arg(long = "peta", group = "unit")]
    peta: bool,
    #[arg(long = "kibi", group = "unit")]
    kibi_long: bool,
    #[arg(long = "mebi", group = "unit")]
    mebi_long: bool,
    #[arg(long = "gibi", group = "unit")]
    gibi_long: bool,
    #[arg(long = "tebi", group = "unit")]
    tebi_long: bool,
    #[arg(long = "pebi", group = "unit")]
    pebi_long: bool,
    #[arg(long = "si")]
    si: bool,
    #[arg(short = 'h')]
    human_readable: bool,
    #[arg(short = 'w')]
    wide: bool,
    #[arg(short = 't')]
    total: bool,
    #[arg(long = "lohi")]
    lohi: bool,
    #[arg(long = "committed")]
    committed: bool,
    #[arg(short = 's')]
    refresh_interval: Option<f64>,
    #[arg(short = 'c')]
    count: Option<u64>,
    #[arg(long = "help", action = clap::ArgAction::Help)]
    help: Option<bool>,
}

fn main() {
    libprocps_rs::init();
    let cli = Cli::parse();
    let unit = if cli.bytes {
        Some(Unit::Bytes)
    } else if cli.kibi || cli.kibi_long {
        Some(Unit::Kibi)
    } else if cli.mebi || cli.mebi_long {
        Some(Unit::Mebi)
    } else if cli.gibi || cli.gibi_long {
        Some(Unit::Gibi)
    } else if cli.kilo {
        Some(Unit::Kilo)
    } else if cli.mega {
        Some(Unit::Mega)
    } else if cli.giga {
        Some(Unit::Giga)
    } else if cli.tera {
        Some(Unit::Tera)
    } else if cli.peta {
        Some(Unit::Peta)
    } else {
        None
    };
    let _ = unit;
}
