mod cli;
mod collector;
mod formatter;
mod models;
mod runner;
mod units;

use cli::Cli;
use clap::Parser;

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
        eprintln!("free: {}", e);
        std::process::exit(1);
    }
}
