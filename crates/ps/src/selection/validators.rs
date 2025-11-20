use super::Filters;
use crate::cli;

pub fn verify_tty_filters(
    cli: &cli::Cli,
    f: &Filters,
    available_ttys: &[String],
) -> Result<(), ()> {
    if !f.tty_filters.is_empty() && !cli.t_bsd_personality {
        for t in &f.tty_filters {
            if t == "?" {
                continue;
            }
            if available_ttys.binary_search(t).is_err() {
                eprintln!("error: TTY could not be found ");
                crate::cli::print_upstream_help_stderr();
                return Err(());
            }
        }
    }
    Ok(())
}
