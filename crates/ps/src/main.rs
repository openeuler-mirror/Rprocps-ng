mod cli;
mod format;
mod runner;

fn main() {
    libproc::init();
    let cli = cli::parse();
    if cli.unsupported_bsd {
        eprintln!("error: unsupported option (BSD syntax) ");
        cli::print_upstream_help_stderr();
        return;
    }
    if cli.opt_a && cli.x_positional {
        eprintln!("error: process selection options conflict ");
        cli::print_upstream_help_stderr();
        return;
    }
    if cli.opt_d && cli.x_positional && cli.r_positional {
        eprintln!("error: process selection options conflict ");
        cli::print_upstream_help_stderr();
        return;
    }
    if let Some(section) = cli.help.as_deref() {
        match section {
            "UPSTREAM" => { cli::print_upstream_help(); return; }
            "simple" | "s" => { cli::print_help_simple(); return; }
            "list" | "l" => { cli::print_help_list(); return; }
            "output" | "o" => { cli::print_help_output(); return; }
            "threads" | "t" => { cli::print_help_threads(); return; }
            "misc" | "m" => { cli::print_help_misc(); return; }
            "all" | "a" => { cli::print_help_all(); return; }
            _ => { cli::print_upstream_help(); return; }
        }
    }
    if cli.version { cli::print_upstream_version(); return; }
    runner::run(&cli);
}