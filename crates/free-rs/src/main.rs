mod cli;
mod format;
mod runner;
mod units;

fn main() {
    libprocps_rs::init();
    let cli = cli::parse();
    if cli.help { cli::print_upstream_help(); return; }
    runner::run(&cli);
}
