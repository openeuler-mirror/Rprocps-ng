mod cli;
mod format;
mod pipeline;
mod runner;
mod selection;
mod sort;
mod util;

fn main() {
    libproc::init();
    let cli = cli::parse();
    if cli.show_format_specifiers {
        cli::print_format_specifiers();
        return;
    }
    if cli.unsupported_bsd {
        eprintln!("error: unsupported option (BSD syntax) ");
        cli::print_upstream_help_stderr();
        return;
    }
    if !cli.quick_pid.is_empty() || cli.q_used_count > 0 {
        if cli.q_used_count > 1 {
            eprintln!("q/-q/--quick-pid can only be used once.");
            return;
        }
        let combined = cli.deselect
            || cli.all_a
            || cli.all_e
            || cli.opt_a
            || cli.opt_d
            || cli.a_positional
            || cli.x_positional
            || cli.t_positional
            || !cli.by_comm.is_empty()
            || !cli.by_rgid.is_empty()
            || !cli.by_group.is_empty()
            || !cli.by_pid.is_empty()
            || !cli.by_ppid.is_empty()
            || !cli.by_sid.is_empty()
            || !cli.by_tty.is_empty()
            || !cli.by_euid.is_empty()
            || !cli.by_ruid.is_empty();
        if combined || cli.q_blank_list {
            eprintln!("q/-q/--quick-pid cannot be combined with other selection options.");
            return;
        }
    }
    if cli.tty_blank_list && !cli.t_bsd_personality {
        eprintln!("error: process ID list syntax error ");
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
            "UPSTREAM" => {
                cli::print_upstream_help();
                return;
            }
            "simple" | "s" => {
                cli::print_help_simple();
                return;
            }
            "list" | "l" => {
                cli::print_help_list();
                return;
            }
            "output" | "o" => {
                cli::print_help_output();
                return;
            }
            "threads" | "t" => {
                cli::print_help_threads();
                return;
            }
            "misc" | "m" => {
                cli::print_help_misc();
                return;
            }
            "all" | "a" => {
                cli::print_help_all();
                return;
            }
            _ => {
                cli::print_upstream_help();
                return;
            }
        }
    }
    if cli.version {
        cli::print_upstream_version();
        return;
    }
    runner::run(&cli);
}
