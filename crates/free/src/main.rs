mod cli;
mod collector;
mod config;
mod error;
mod formatter;
mod models;
mod runner;
mod types;
mod units;

use clap::Parser;
use cli::Cli;

fn main() {
    let args = Cli::parse();

    if args.help {
        cli::print_upstream_help();
        return;
    }

    if args.version {
        cli::print_upstream_version();
        return;
    }

    if let Err(e) = runner::run(&args) {
        eprintln!("free: {e}");
        std::process::exit(1);
    }
}
