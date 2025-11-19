use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "uptime", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help")]
    pub help: bool,
    #[arg(short = 'c', long = "container")]
    pub container: bool,
    #[arg(short = 'p', long = "pretty")]
    pub pretty: bool,
    #[arg(short = 'r', long = "raw")]
    pub raw: bool,
    #[arg(short = 's', long = "since")]
    pub since: bool,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

pub fn parse() -> Cli {
    let mut invalid_short: Option<char> = None;
    let mut invalid_any: Option<String> = None;
    let mut has_positional: bool = false;
    let mut args = std::env::args();
    let _prog = args.next();
    for a in args {
        if a.is_empty() {
            has_positional = true;
            continue;
        }
        if a.starts_with("--") {
            match a.as_str() {
                "--help" | "--version" | "--container" | "--pretty" | "--raw" | "--since" => {}
                _ => {
                    invalid_any = Some(a);
                    break;
                }
            }
        } else if a.starts_with('-') {
            let s = a.as_str();
            if s.len() >= 2 {
                let tail = &s[1..];
                if tail.len() == 1 {
                    match tail.chars().next().unwrap() {
                        'h' | 'V' | 'c' | 'p' | 'r' | 's' => {}
                        ch => {
                            invalid_short = Some(ch);
                            break;
                        }
                    }
                } else {
                    for ch in tail.chars() {
                        match ch {
                            'h' | 'V' | 'c' | 'p' | 'r' | 's' => {}
                            x => {
                                invalid_short = Some(x);
                                break;
                            }
                        }
                    }
                    if invalid_short.is_some() {
                        break;
                    }
                }
            } else {
                has_positional = true;
            }
        } else {
            has_positional = true;
        }
    }
    if let Some(ch) = invalid_short {
        println!("uptime: invalid option -- '{}'", ch);
        print_upstream_help();
        std::process::exit(1);
    }
    if invalid_any.is_some() || has_positional {
        print_upstream_help();
        std::process::exit(1);
    }
    Cli::parse()
}

pub fn print_upstream_help() {
    let lines = [
        "",
        "Usage:",
        " uptime [options]",
        "",
        "Options:",
        " -c, --container show container uptime",
        " -p, --pretty   show uptime in pretty format",
        " -r, --raw      show uptime values in raw format",
        " -s, --since    system up since",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see uptime(1).",
    ];
    for l in lines {
        println!("{}", l);
    }
}

pub fn print_upstream_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
