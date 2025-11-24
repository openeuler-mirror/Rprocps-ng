mod cli;
mod format;
mod runner;
mod time;

fn main() {
    libproc::init();
    let cli = cli::parse();
    
    if cli.help {
        cli::print_help();
        return;
    }
    
    if cli.version {
        cli::print_version();
        return;
    }
    
    runner::run(&cli);
}
