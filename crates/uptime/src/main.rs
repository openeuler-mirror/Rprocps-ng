mod cli;
mod format;
mod runner;

fn main() {
    libprocps_rs::init();
    let cli = cli::parse();
    if cli.help { cli::print_upstream_help(); return; }
    if cli.version { cli::print_upstream_version(); return; }
    runner::run(&cli);
}