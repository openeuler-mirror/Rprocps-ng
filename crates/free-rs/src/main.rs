use clap::{ArgGroup, Parser};
use std::io::Write;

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
    #[arg(short = 'b', long = "bytes", group = "unit")]
    bytes: bool,
    #[arg(short = 'k', long = "kibi", group = "unit")]
    kibi: bool,
    #[arg(short = 'm', long = "mebi", group = "unit")]
    mebi: bool,
    #[arg(short = 'g', long = "gibi", group = "unit")]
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
    #[arg(long = "tebi", group = "unit")]
    tebi: bool,
    #[arg(long = "pebi", group = "unit")]
    pebi: bool,
    #[arg(long = "si")]
    si: bool,
    #[arg(short = 'h', long = "human")]
    human_readable: bool,
    #[arg(short = 'w', long = "wide")]
    wide: bool,
    #[arg(short = 't', long = "total")]
    total: bool,
    #[arg(short = 'l', long = "lohi")]
    lohi: bool,
    #[arg(short = 'v', long = "committed")]
    committed: bool,
    #[arg(short = 'L', long = "line")]
    line: bool,
    #[arg(short = 's', long = "seconds")]
    refresh_interval: Option<f64>,
    #[arg(short = 'c', long = "count")]
    count: Option<u64>,
    #[arg(long = "help")]
    help: bool,
}

fn print_upstream_help() {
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
    for l in lines { println!("{}", l); }
}

fn format_free_output<W: std::io::Write>(mut w: W, stats: &libprocps_rs::sysinfo::memory::MemoryStats, _human_readable: bool) -> std::io::Result<()> {
    write!(w, "               total        used        free      shared  buff/cache   available\n")?;
    write!(
        w,
        "Mem:    {:>12}{:>12}{:>12}{:>12}{:>12}{:>12}\n",
        stats.total, stats.used, stats.free, stats.shared, stats.buff_cache, stats.available
    )?;
    write!(
        w,
        "Swap:   {:>12}{:>12}{:>12}\n",
        stats.swap_total, stats.swap_used, stats.swap_free
    )?;
    Ok(())
}

fn main() {
    libprocps_rs::init();
    let cli = Cli::parse();
    if cli.help { print_upstream_help(); return; }
    let unit = if cli.bytes {
        Some(Unit::Bytes)
    } else if cli.kibi {
        Some(Unit::Kibi)
    } else if cli.mebi {
        Some(Unit::Mebi)
    } else if cli.gibi {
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

    let iterations = match cli.refresh_interval {
        Some(_) => cli.count.unwrap_or(1),
        None => 1,
    };
    if iterations > 1 {
        let mut buf = Vec::with_capacity(256);
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        for _ in 0..iterations {
            let mi = match libprocps_rs::procfs::meminfo::read_meminfo() {
                Ok(m) => m,
                Err(_) => {
                    return;
                }
            };
            let stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
            buf.clear();
            {
                let mut cursor = std::io::Cursor::new(&mut buf);
                let _ = format_free_output(&mut cursor, &stats, cli.human_readable);
            }
            let _ = out.write_all(&buf);
            if let Some(s) = cli.refresh_interval {
                if s > 0.0 {
                    std::thread::sleep(std::time::Duration::from_secs_f64(s));
                }
            }
        }
    } else {
        let mi = match libprocps_rs::procfs::meminfo::read_meminfo() {
            Ok(m) => m,
            Err(_) => {
                return;
            }
        };
        let stats = libprocps_rs::sysinfo::memory::compute_memory_stats(&mi);
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        let _ = format_free_output(&mut out, &stats, cli.human_readable);
    }
}
