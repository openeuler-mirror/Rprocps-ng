mod app;
mod cli;
mod data;
mod output;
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
    
    app::run(&cli);
}
