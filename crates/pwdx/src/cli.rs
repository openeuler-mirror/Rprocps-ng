use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "pwdx", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(value_name = "pid", num_args = 1..)]
    pub pids: Vec<i32>,
    #[arg(short = 'h', long = "help")]
    pub help: bool,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

pub struct PidEntry {
    pub pid: i32,
    pub original: String,
}

pub fn parse() -> Vec<PidEntry> {
    let mut has_positional: bool = false;
    let mut invalid_short: Option<char> = None;
    let mut invalid_any: Option<String> = None;
    let mut help_flag: bool = false;
    let mut version_flag: bool = false;
    let mut pid_entries: Vec<PidEntry> = Vec::new();
    let mut args = std::env::args();
    let _prog = args.next();
    for a in args {
        if a.is_empty() { continue; }
        if a.starts_with("--") {
            match a.as_str() {
                "--help" => { help_flag = true; }
                "--version" => { version_flag = true; }
                _ => { invalid_any = Some(a); break; }
            }
        } else if a.starts_with('-') {
            let s = a.as_str();
            if s.len() >= 2 {
                let tail = &s[1..];
                for ch in tail.chars() {
                    match ch {
                        'h' => { help_flag = true; }
                        'V' => { version_flag = true; }
                        x => { invalid_short = Some(x); break; }
                    }
                }
                if invalid_short.is_some() { break; }
            } else {
                has_positional = true;
            }
        } else {
            has_positional = true;
            // 验证 PID 是否为有效数字
            match a.parse::<i32>() {
                Ok(pid) => {
                    // PID 0 是无效的
                    if pid == 0 {
                        eprintln!("pwdx: invalid process id: {a}");
                        std::process::exit(1);
                    }
                    // 对于带前导零的 PID，原版 pwdx 会保留原始字符串
                    // 但实际查找时使用解析后的数字值
                    // 由于带前导零的字符串解析后会去掉前导零，
                    // 如果原始字符串和解析后的数字不匹配，说明有前导零
                    // 这种情况下，原版 pwdx 会使用原始字符串作为 PID 来查找
                    // 但 /proc/<pid> 目录名不会有前导零，所以会找不到
                    pid_entries.push(PidEntry { pid, original: a });
                }
                Err(_) => {
                    eprintln!("pwdx: invalid process id: {a}");
                    std::process::exit(1);
                }
            }
        }
    }
    if let Some(ch) = invalid_short {
        eprintln!("pwdx: invalid option -- '{ch}'");
        print_upstream_help_stderr();
        std::process::exit(1);
    }
    if let Some(opt) = invalid_any {
        eprintln!("pwdx: unrecognized option '{opt}'");
        print_upstream_help_stderr();
        std::process::exit(1);
    }
    if help_flag { print_upstream_help(); std::process::exit(0); }
    if version_flag { print_upstream_version(); std::process::exit(0); }
    if !has_positional { print_upstream_help_stderr(); std::process::exit(1); }
    pid_entries
}

pub fn print_upstream_help() {
    let lines = [
        "",
        "Usage:",
        " pwdx [options] pid...",
        "",
        "Options:",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see pwdx(1).",
    ];
    for l in lines { println!("{l}"); }
}

pub fn print_upstream_help_stderr() {
    let lines = [
        "",
        "Usage:",
        " pwdx [options] pid...",
        "",
        "Options:",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see pwdx(1).",
    ];
    for l in lines { eprintln!("{l}"); }
}

pub fn print_upstream_version() {
    println!("pwdx from procps-ng 4.0.5");
}
