//! 命令行参数解析
//! 
//! 完全对齐 procps-ng 4.0.5 的 pidof 参数解析行为

use crate::types::Config;

/// 解析命令行参数
pub fn parse() -> Config {
    let mut config = Config::default();
    let mut args = std::env::args().skip(1);
    
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" | "--single-shot" => config.single_shot = true,
            "-c" | "--check-root" => config.check_root = true,
            "-q" | "--quiet" => config.quiet = true,
            "-w" | "--with-workers" => config.with_workers = true,
            "-x" | "--scripts" => config.scripts = true,
            "-h" | "--help" => {
                config.help = true;
                return config;
            }
            "-V" | "--version" => {
                config.version = true;
                return config;
            }
            "-o" | "--omit-pid" => {
                if let Some(pids_str) = args.next() {
                    parse_omit_pids(&mut config, &pids_str);
                } else {
                    eprintln!("pidof: option requires an argument -- 'o'");
                    print_usage_stderr();
                    std::process::exit(2);
                }
            }
            "-S" | "--separator" => {
                if let Some(sep) = args.next() {
                    config.separator = sep;
                } else {
                    eprintln!("pidof: option requires an argument -- 'S'");
                    print_usage_stderr();
                    std::process::exit(2);
                }
            }
            s if s.starts_with('-') => {
                eprintln!("pidof: invalid option -- '{}'", s.trim_start_matches('-'));
                print_usage_stderr();
                std::process::exit(2);
            }
            program => {
                config.programs.push(program.to_string());
            }
        }
    }
    
    if config.programs.is_empty() {
        print_usage_stderr();
        std::process::exit(2);
    }
    
    config
}

/// 解析要忽略的PID
fn parse_omit_pids(config: &mut Config, pids_str: &str) {
    for pid_part in pids_str.split(',') {
        let pid_part = pid_part.trim();
        if pid_part == "%PPID" {
            // 获取父进程PID
            #[cfg(unix)]
            {
                use std::os::unix::process::parent_id;
                config.omit_pids.insert(parent_id() as i32);
            }
            #[cfg(not(unix))]
            {
                // 非 Unix 系统上忽略 %PPID
                eprintln!("pidof: warning: %PPID not supported on this platform");
            }
        } else if let Ok(pid) = pid_part.parse::<i32>() {
            config.omit_pids.insert(pid);
        }
    }
}

/// 打印帮助信息
pub fn print_help() {
    println!("Usage: pidof [options] program [program...]");
    println!();
    println!("Options:");
    println!("  -s, --single-shot      return only one PID");
    println!("  -c, --check-root       omit processes with different root");
    println!("  -q, --quiet            quiet mode, only set the exit code");
    println!("  -w, --with-workers     show kernel workers too");
    println!("  -x, --scripts          return PIDs of shells running scripts");
    println!("  -o, --omit-pid <PID>   omit processes with PID");
    println!("  -S, --separator <SEP>  use SEP as separator (default: space)");
    println!("  -h, --help             display this help and exit");
    println!("  -V, --version          output version information and exit");
}

/// 打印使用说明到stderr
fn print_usage_stderr() {
    eprintln!("Usage: pidof [options] program [program...]");
}

/// 打印版本信息
pub fn print_version() {
    println!("pidof from procps-ng 4.0.5 (Rust implementation)");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_omit_pids_single() {
        let mut config = Config::default();
        parse_omit_pids(&mut config, "123");
        assert!(config.omit_pids.contains(&123));
    }
    
    #[test]
    fn test_parse_omit_pids_multiple() {
        let mut config = Config::default();
        parse_omit_pids(&mut config, "123,456,789");
        assert!(config.omit_pids.contains(&123));
        assert!(config.omit_pids.contains(&456));
        assert!(config.omit_pids.contains(&789));
    }
    
    #[test]
    fn test_parse_omit_pids_with_spaces() {
        let mut config = Config::default();
        parse_omit_pids(&mut config, "123, 456 , 789");
        assert!(config.omit_pids.contains(&123));
        assert!(config.omit_pids.contains(&456));
        assert!(config.omit_pids.contains(&789));
    }
    
    #[test]
    #[cfg(unix)]
    fn test_parse_omit_pids_ppid() {
        use std::os::unix::process::parent_id;
        let mut config = Config::default();
        parse_omit_pids(&mut config, "%PPID");
        assert!(config.omit_pids.contains(&(parent_id() as i32)));
    }
}