mod cli;
mod models;
mod collector;
mod format;
mod runner;
mod units;

fn main() {
    libproc::init();
    let cli = cli::parse();
    if cli.help {
        cli::print_upstream_help();
        return;
    }
    if cli.version {
        cli::print_upstream_version();
        return;
    }
    if let Some(s) = cli.refresh_interval {
        if s <= 0.0 {
            let sval = if s.fract() == 0.0 {
                format!("{}", s as i64)
            } else {
                format!("{s}")
            };
            eprintln!("free: seconds argument `{sval}' is not positive number");
            std::process::exit(1);
        }
    }
    if let Some(n) = cli.count {
        if n <= 0 {
            eprintln!(
                "free: failed to parse count argument: '{n}': Numerical result out of range"
            );
            std::process::exit(1);
        }
    }
    runner::run(&cli);
}
