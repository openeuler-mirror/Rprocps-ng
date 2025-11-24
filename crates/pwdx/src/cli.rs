//! pwdx 命令行参数解析
//!
//! 手动解析参数以完全对齐原生 pwdx 的行为，包括错误消息格式

/// 表示一个 PID 条目，包含原始字符串
#[derive(Debug, Clone)]
pub struct PidEntry {
    /// 原始输入的字符串（用于输出，保留前导零等格式）
    pub original: String,
}

/// 解析命令行参数
///
/// 完全对齐原生 pwdx 的参数解析行为：
/// - 支持 -h/--help 和 -V/--version
/// - 验证 PID 必须是正整数
/// - 保留原始字符串用于输出（处理前导零等情况）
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
        if a.is_empty() {
            continue;
        }
        if a.starts_with("--") {
            match a.as_str() {
                "--help" => {
                    help_flag = true;
                }
                "--version" => {
                    version_flag = true;
                }
                _ => {
                    invalid_any = Some(a);
                    break;
                }
            }
        } else if a.starts_with('-') {
            let s = a.as_str();
            if s.len() >= 2 {
                let tail = &s[1..];
                for ch in tail.chars() {
                    match ch {
                        'h' => {
                            help_flag = true;
                        }
                        'V' => {
                            version_flag = true;
                        }
                        x => {
                            invalid_short = Some(x);
                            break;
                        }
                    }
                }
                if invalid_short.is_some() {
                    break;
                }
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
                    // 保留原始字符串用于输出
                    // 对于带前导零的 PID（如 "001"），原版 pwdx 会保留原始格式
                    // 但由于 /proc 目录中不存在带前导零的目录名，查找会失败
                    pid_entries.push(PidEntry { original: a });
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
        print_help_stderr();
        std::process::exit(1);
    }
    if let Some(opt) = invalid_any {
        eprintln!("pwdx: unrecognized option '{opt}'");
        print_help_stderr();
        std::process::exit(1);
    }
    if help_flag {
        print_help();
        std::process::exit(0);
    }
    if version_flag {
        print_version();
        std::process::exit(0);
    }
    if !has_positional {
        print_help_stderr();
        std::process::exit(1);
    }
    pid_entries
}

/// 打印帮助信息到标准输出
fn print_help() {
    println!();
    println!("Usage:");
    println!(" pwdx [options] pid...");
    println!();
    println!("Options:");
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see pwdx(1).");
}

/// 打印帮助信息到标准错误输出
fn print_help_stderr() {
    eprintln!();
    eprintln!("Usage:");
    eprintln!(" pwdx [options] pid...");
    eprintln!();
    eprintln!("Options:");
    eprintln!(" -h, --help     display this help and exit");
    eprintln!(" -V, --version  output version information and exit");
    eprintln!();
    eprintln!("For more details see pwdx(1).");
}

/// 打印版本信息
fn print_version() {
    println!("pwdx from procps-ng 4.0.5");
}
