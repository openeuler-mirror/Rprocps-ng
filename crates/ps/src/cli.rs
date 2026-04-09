//! 命令行参数解析模块
//!
//! 本模块负责解析 ps 命令的所有命令行参数，支持 BSD、UNIX、GNU 三种风格。
//!
//! # 参数风格
//!
//! ps 命令支持三种参数风格：
//!
//! - **BSD 风格**: 不带连字符的参数，如 `aux`、`lax`
//! - **UNIX 风格**: 带单连字符的参数，如 `-ef`、`-A`
//! - **GNU 风格**: 带双连字符的参数，如 `--help`、`--version`
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::cli;
//!
//! // 解析命令行参数
//! let args = cli::parse();
//!
//! // 处理帮助选项
//! if let Some(section) = &args.help {
//!     cli::print_help(Some(section));
//! }
//!
//! // 处理版本选项
//! if args.version {
//!     cli::print_version();
//! }
//! ```


/// ps 命令行参数
#[derive(Debug, Clone, Default)]
pub struct Cli {
    // ==================== 基本选项 ====================
    /// 显示所有进程 (-A)
    pub all_a: bool,

    /// 显示所有进程 (-e)
    pub all_e: bool,

    /// 显示所有有 TTY 的进程（除会话领导者）(-a)
    pub all_with_tty: bool,

    /// 显示所有进程（除会话领导者）(-d)
    pub all_no_leaders: bool,

    /// 反向选择 (-N, --deselect)
    pub deselect: bool,

    /// 显示当前终端的所有进程 (T)
    pub current_terminal: bool,

    // ==================== 列表选择选项 ====================
    /// 按命令名选择 (-C)
    pub command: Vec<String>,

    /// 按真实组 ID 选择 (-G, --Group)
    pub real_group: Vec<String>,

    /// 按会话或有效组名选择 (-g, --group)
    pub effective_group: Vec<String>,

    /// 按进程 ID 选择 (-p, --pid)
    pub pid: Vec<String>,

    /// 按父进程 ID 选择 (--ppid)
    pub ppid: Vec<String>,

    /// 快速模式按进程 ID 选择 (-q, --quick-pid)
    pub quick_pid: Vec<String>,

    /// 按会话 ID 选择 (-s, --sid)
    pub sid: Vec<String>,

    /// 按终端选择 (-t, --tty)
    pub tty: Vec<String>,

    /// 按有效用户 ID 选择 (-u, --user)
    pub effective_user: Vec<String>,

    /// 按真实用户 ID 选择 (-U, --User)
    pub real_user: Vec<String>,

    // ==================== 容器过滤选项 ====================
    /// 按容器 ID 选择 (--container)
    pub container: Vec<String>,

    /// 按 Pod 名称选择 (--pod)
    pub pod: Vec<String>,

    /// 按 Namespace 选择 (--namespace)
    pub namespace_filter: Vec<String>,

    // ==================== 容器控制选项 ====================
    /// 显式禁用容器感知功能 (--no-container)
    pub no_container: bool,

    // ==================== 输出格式选项 ====================
    /// 额外完整格式 (-F)
    pub extra_full: bool,

    /// 完整格式 (-f)
    pub full: bool,

    /// 显示进程树 (--forest)
    pub forest: bool,

    /// 显示进程层级 (-H)
    pub hierarchy: bool,

    /// 作业格式 (-j)
    pub jobs: bool,

    /// 长格式 (-l)
    pub long: bool,

    /// 用户自定义格式 (-o, --format)
    pub format: Option<String>,

    /// 预加载默认列的自定义格式 (-O)
    pub format_preload: Option<String>,

    // ==================== 线程显示选项 ====================
    /// 显示 LWP 和 NLWP 列 (-L)
    pub show_lwp: bool,

    /// 在进程后显示线程 (-m)
    pub show_threads: bool,

    // ==================== 杂项选项 ====================
    /// 与 -l 一起使用时显示调度类 (-c)
    pub show_class: bool,

    /// 指定排序顺序 (--sort)
    pub sort: Option<String>,

    /// 显示当前用户所有有 TTY 的进程，并改变输出格式 (-S)
    pub show_all_tty: bool,

    /// 包含已终止子进程数据 (--cumulative)
    pub cumulative: bool,

    /// 不打印表头 (--no-headers)
    pub no_headers: bool,

    /// 每页重复表头 (--headers)
    pub repeat_headers: bool,

    /// 设置屏幕宽度 (--cols, --columns, --width)
    pub width: Option<usize>,

    /// 无限输出宽度 (-w)
    pub wide: u8,

    // ==================== 帮助和版本 ====================
    /// 显示帮助信息 (--help)
    pub help: Option<String>,

    /// 显示版本信息 (-V, --version)
    pub version: bool,

    /// 显示格式说明符 (L)
    pub show_format_specifiers: bool,

    // ==================== BSD 风格选项（通过位置参数解析）====================
    /// BSD 风格参数
    pub bsd_args: Vec<String>,

    // ==================== BSD 风格标志（解析后设置）====================
    /// BSD 风格 a: 显示所有有 TTY 的进程（包括其他用户）
    pub bsd_all_with_tty: bool,

    /// BSD 风格 x: 显示没有控制终端的进程
    pub bsd_no_tty: bool,

    /// BSD 风格 r: 只显示运行中的进程
    pub bsd_running_only: bool,

    /// BSD 风格 u: 用户导向格式
    pub bsd_user_format: bool,

    /// BSD 风格 f: ASCII 艺术进程树
    pub bsd_forest: bool,

    /// BSD 风格 j: BSD 作业控制格式
    pub bsd_jobs: bool,

    /// BSD 风格 l: BSD 长格式
    pub bsd_long: bool,

    /// BSD 风格 s: 信号格式
    pub bsd_signal: bool,

    /// BSD 风格 v: 虚拟内存格式
    pub bsd_vm: bool,

    /// BSD 风格 H: 将线程显示为进程
    pub bsd_threads_as_processes: bool,

    /// BSD 风格 c: 显示真实命令名
    pub bsd_true_command: bool,

    /// BSD 风格 e: 在命令后显示环境变量
    pub bsd_show_env: bool,

    /// BSD 风格 n: 显示数字 UID 和 WCHAN
    pub bsd_numeric: bool,

    /// BSD 风格 k: 排序键
    pub bsd_sort: Option<String>,

    /// BSD 风格 p: 按 PID 选择
    pub bsd_pid: Vec<i32>,

    /// BSD 风格 t: 按终端选择
    pub bsd_tty: Vec<String>,

    /// BSD 风格 U: 按用户选择
    pub bsd_user: Vec<String>,

    /// BSD 风格 o: 自定义格式
    pub bsd_format: Option<String>,

    /// BSD 风格 m: 显示线程
    pub bsd_show_threads: bool,

    /// BSD 风格 w: 宽输出（用于 personality 检测）
    pub bsd_wide: bool,

    /// BSD 风格 T: 当前终端（用于区分 -T 和 T）
    pub bsd_current_terminal: bool,

    // ==================== AI-Ready结构化输出选项 ====================
    /// 输出JSON格式 (--json)
    pub json: bool,

    /// 输出YAML格式 (--yaml)
    pub yaml: bool,

    /// 美化JSON输出 (--pretty, 仅与--json一起使用)
    pub pretty: bool,

    /// 显示Schema版本和定义 (--schema-version)
    pub schema_version: bool,
}

impl Cli {
    pub fn try_parse() -> Result<Self, String> {
        let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
        Self::try_parse_from(args)
    }

    pub fn try_parse_from<I, T>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut cli = Cli::default();
        let mut raw_args: Vec<String> = iter.into_iter()
            .map(|s| s.into().into_string().unwrap_or_default())
            .collect();
            
        if raw_args.is_empty() { return Ok(cli); }
        let _program = raw_args.remove(0);

        let mut i = 0;
        while i < raw_args.len() {
            let arg = raw_args[i].clone();
            
            if arg.starts_with("--") {
                if arg == "--" {
                    cli.bsd_args.extend(raw_args[i+1..].iter().cloned());
                    break;
                }
                
                let mut parts = arg[2..].splitn(2, '=');
                let key = parts.next().unwrap();
                let val_opt = parts.next().map(|s| s.to_string());
                
                macro_rules! get_val {
                    () => {
                        if let Some(v) = val_opt { v }
                        else if i + 1 < raw_args.len() {
                            i += 1;
                            raw_args[i].clone()
                        } else {
                            return Err(format!("option '--{}' requires an argument", key));
                        }
                    }
                }

                match key {
                    "deselect" => cli.deselect = true,
                    "Group" => cli.real_group.extend(get_val!().split(',').map(|s| s.to_string())),
                    "group" => cli.effective_group.extend(get_val!().split(',').map(|s| s.to_string())),
                    "pid" => cli.pid.extend(get_val!().split(',').map(|s| s.to_string())),
                    "ppid" => cli.ppid.extend(get_val!().split(',').map(|s| s.to_string())),
                    "quick-pid" => cli.quick_pid.extend(get_val!().split(',').map(|s| s.to_string())),
                    "sid" => cli.sid.extend(get_val!().split(',').map(|s| s.to_string())),
                    "tty" => cli.tty.extend(get_val!().split(',').map(|s| s.to_string())),
                    "user" => cli.effective_user.extend(get_val!().split(',').map(|s| s.to_string())),
                    "User" => cli.real_user.extend(get_val!().split(',').map(|s| s.to_string())),
                    "container" => cli.container.extend(get_val!().split(',').map(|s| s.to_string())),
                    "pod" => cli.pod.extend(get_val!().split(',').map(|s| s.to_string())),
                    "namespace" => cli.namespace_filter.extend(get_val!().split(',').map(|s| s.to_string())),
                    "no-container" => cli.no_container = true,
                    "forest" => cli.forest = true,
                    "format" => cli.format = Some(get_val!()),
                    "sort" => cli.sort = Some(get_val!()),
                    "cumulative" => cli.cumulative = true,
                    "no-headers" => cli.no_headers = true,
                    "headers" => cli.repeat_headers = true,
                    "cols" | "columns" | "width" => {
                        let v = get_val!();
                        cli.width = Some(v.parse().map_err(|_| format!("invalid value for '--{}'", key))?);
                    }
                    "help" => {
                        if let Some(v) = val_opt {
                            cli.help = Some(v);
                        } else if i + 1 < raw_args.len() && !raw_args[i+1].starts_with('-') {
                            i += 1;
                            cli.help = Some(raw_args[i].clone());
                        } else {
                            cli.help = Some("".to_string());
                        }
                        return Err("DisplayHelp".to_string());
                    }
                    "version" => {
                        cli.version = true;
                        return Err("DisplayVersion".to_string());
                    }
                    "json" => cli.json = true,
                    "yaml" => cli.yaml = true,
                    "pretty" => cli.pretty = true,
                    "schema-version" => cli.schema_version = true,
                    _ => {
                        eprintln!("error: unknown gnu long option");
                        crate::cli::print_error_usage();
                        std::process::exit(1);
                    }
                }
            } else if arg.starts_with('-') && arg.len() > 1 {
                let mut chars = arg.chars().peekable();
                chars.next(); // skip '-'
                
                while let Some(c) = chars.next() {
                    macro_rules! get_val_short {
                        () => {
                            {
                                let rest: String = chars.clone().collect();
                                if !rest.is_empty() {
                                    // consume rest
                                    while chars.next().is_some() {}
                                    rest
                                } else if i + 1 < raw_args.len() {
                                    i += 1;
                                    raw_args[i].clone()
                                } else {
                                    return Err(format!("option requires an argument -- '{}'", c));
                                }
                            }
                        }
                    }

                    match c {
                        'A' => cli.all_a = true,
                        'e' => cli.all_e = true,
                        'a' => cli.all_with_tty = true,
                        'd' => cli.all_no_leaders = true,
                        'N' => cli.deselect = true,
                        'T' => cli.current_terminal = true,
                        'F' => cli.extra_full = true,
                        'f' => cli.full = true,
                        'H' => cli.hierarchy = true,
                        'j' => cli.jobs = true,
                        'l' => cli.long = true,
                        'L' => cli.show_lwp = true,
                        'm' => cli.show_threads = true,
                        'c' => cli.show_class = true,
                        'S' => cli.show_all_tty = true,
                        'w' => cli.wide = cli.wide.saturating_add(1),
                        'V' => {
                            cli.version = true;
                            return Err("DisplayVersion".to_string());
                        }
                        
                        'C' => { let v = get_val_short!(); cli.command.extend(v.split(',').map(|s| s.to_string())); },
                        'G' => { let v = get_val_short!(); cli.real_group.extend(v.split(',').map(|s| s.to_string())); },
                        'g' => { let v = get_val_short!(); cli.effective_group.extend(v.split(',').map(|s| s.to_string())); },
                        'p' => { let v = get_val_short!(); cli.pid.extend(v.split(',').map(|s| s.to_string())); },
                        'q' => { let v = get_val_short!(); cli.quick_pid.extend(v.split(',').map(|s| s.to_string())); },
                        's' => { let v = get_val_short!(); cli.sid.extend(v.split(',').map(|s| s.to_string())); },
                        't' => { let v = get_val_short!(); cli.tty.extend(v.split(',').map(|s| s.to_string())); },
                        'u' => { let v = get_val_short!(); cli.effective_user.extend(v.split(',').map(|s| s.to_string())); },
                        'U' => { let v = get_val_short!(); cli.real_user.extend(v.split(',').map(|s| s.to_string())); },
                        'o' => { let v = get_val_short!(); cli.format = Some(v); },
                        'O' => { let v = get_val_short!(); cli.format_preload = Some(v); },
                        
                        _ => {
                            eprintln!("error: unsupported SysV option");
                            crate::cli::print_error_usage();
                            std::process::exit(1);
                        }
                    }
                }
            } else {
                cli.bsd_args.push(arg);
            }
            i += 1;
        }

        Ok(cli)
    }
}

/// 解析命令行参数
pub fn parse() -> Cli {
    match Cli::try_parse() {
        Ok(mut cli) => {
            parse_bsd_args(&mut cli);
            cli
        }
        Err(e) => {
            if e == "DisplayHelp" {
                print_help(Some(""));
                std::process::exit(0);
            } else if e == "DisplayVersion" {
                print_version();
                std::process::exit(0);
            } else {
                eprintln!("ps: {}", e);
                std::process::exit(1);
            }
        }
    }
}

/// 从参数列表解析（用于测试）
pub fn parse_from<I, T>(iter: I) -> Cli
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    match Cli::try_parse_from(iter) {
        Ok(mut cli) => {
            parse_bsd_args(&mut cli);
            cli
        }
        Err(e) => {
            if e == "DisplayHelp" {
                print_help(Some(""));
                std::process::exit(0);
            } else if e == "DisplayVersion" {
                print_version();
                std::process::exit(0);
            } else {
                eprintln!("ps: {}", e);
                std::process::exit(1);
            }
        }
    }
}

fn parse_bsd_args(cli: &mut Cli) {
    let args = cli.bsd_args.clone();
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        // 如果遇到以 - 开头的参数，说明是 clap 未识别的选项
        // 因为 bsd_args 是通过 trailing_var_arg = true 捕获的
        if arg.starts_with('-') {
            if arg.starts_with("--") {
                eprintln!("error: unknown gnu long option");
            } else {
                eprintln!("error: unsupported SysV option");
            }
            crate::cli::print_error_usage();
            std::process::exit(1);
        }

        let mut chars = arg.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                'a' => cli.bsd_all_with_tty = true,
                'x' => cli.bsd_no_tty = true,
                'r' => cli.bsd_running_only = true,
                'u' => cli.bsd_user_format = true,
                'f' => cli.bsd_forest = true,
                'j' => cli.bsd_jobs = true,
                'l' => cli.bsd_long = true,
                's' => cli.bsd_signal = true,
                'v' => cli.bsd_vm = true,
                'H' => cli.bsd_threads_as_processes = true,
                'c' => cli.bsd_true_command = true,
                'e' => cli.bsd_show_env = true,
                'n' => cli.bsd_numeric = true,
                'm' => cli.bsd_show_threads = true,
                'L' => cli.show_format_specifiers = true,
                'V' => cli.version = true,
                'T' => {
                    cli.current_terminal = true;
                    // 标记使用了 BSD 风格的 T 选项，用于区分 -T 和 T
                    cli.bsd_current_terminal = true;
                }
                'w' => {
                    cli.wide = cli.wide.saturating_add(1);
                    // 标记使用了 BSD 风格的 w 选项，用于 personality 检测
                    cli.bsd_wide = true;
                }
                'k' => {
                    // 收集排序键
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_sort = Some(rest);
                    } else if i + 1 < args.len() {
                        // 如果当前参数后面没有内容，尝试从下一个参数读取
                        cli.bsd_sort = Some(args[i + 1].clone());
                        i += 1; // 跳过下一个参数
                    }
                    break;
                }
                'p' => {
                    // 收集 PID
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        if let Ok(pid) = rest.parse::<i32>() {
                            cli.bsd_pid.push(pid);
                        }
                    } else if i + 1 < args.len() {
                        // 如果当前参数后面没有内容，尝试从下一个参数读取
                        if let Ok(pid) = args[i + 1].parse::<i32>() {
                            cli.bsd_pid.push(pid);
                            i += 1; // 跳过下一个参数
                        }
                    }
                    break;
                }
                't' => {
                    // 收集终端
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_tty.push(rest);
                    } else if i + 1 < args.len() {
                        // 如果当前参数后面没有内容，尝试从下一个参数读取
                        cli.bsd_tty.push(args[i + 1].clone());
                        i += 1; // 跳过下一个参数
                    }
                    break;
                }
                'U' => {
                    // 收集用户
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_user.push(rest);
                    } else if i + 1 < args.len() {
                        // 如果当前参数后面没有内容，尝试从下一个参数读取
                        cli.bsd_user.push(args[i + 1].clone());
                        i += 1; // 跳过下一个参数
                    }
                    break;
                }
                'o' => {
                    // 收集格式
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_format = Some(rest);
                    } else if i + 1 < args.len() {
                        // 如果当前参数后面没有内容，尝试从下一个参数读取
                        cli.bsd_format = Some(args[i + 1].clone());
                        i += 1; // 跳过下一个参数
                    }
                    break;
                }
                _ => {
                    // 尝试解析为 PID
                    if c.is_ascii_digit() {
                        let mut num_str = c.to_string();
                        while let Some(&next_c) = chars.peek() {
                            if next_c.is_ascii_digit() {
                                num_str.push(chars.next().unwrap());
                            } else {
                                break;
                            }
                        }
                        if let Ok(pid) = num_str.parse::<i32>() {
                            cli.bsd_pid.push(pid);
                        }
                    }
                }
            }
        }

        i += 1;
    }
}

/// 打印帮助信息
pub fn print_help(section: Option<&str>) {
    match section {
        Some("simple") | Some("s") => print_simple_help(),
        Some("list") | Some("l") => print_list_help(),
        Some("output") | Some("o") => print_output_help(),
        Some("threads") | Some("t") => print_threads_help(),
        Some("misc") | Some("m") => print_misc_help(),
        Some("all") | Some("a") => print_all_help(),
        _ => print_default_help(),
    }
}

/// 打印错误时的用法信息（输出到 stderr）
pub fn print_error_usage() {
    eprint!(
        r#"
Usage:
 ps [options]

 Try 'ps --help <simple|list|output|threads|misc|all>'
  or 'ps --help <s|l|o|t|m|a>'
 for additional help text.

For more details see ps(1).
"#
    );
}

fn print_default_help() {
    print!(
        r#"
Usage:
 ps [options]

 Try 'ps --help <simple|list|output|threads|misc|all>'
  or 'ps --help <s|l|o|t|m|a>'
 for additional help text.

For more details see ps(1).
"#
    );
}

fn print_simple_help() {
    print!(
        r#"
Usage:
 ps [options]

Basic options:
 -A, -e               all processes
 -a                   all with tty, except session leaders
  a                   all with tty, including other users
 -d                   all except session leaders
 -N, --deselect       negate selection
  r                   only running processes
  T                   all processes on this terminal
  x                   processes without controlling ttys

For more details see ps(1).
"#
    );
}

fn print_list_help() {
    print!(
        r#"
Usage:
 ps [options]

Selection by list:
 -C <command>         command name
 -G, --Group <GID>    real group id or name
 -g, --group <group>  session or effective group name
 -p, p, --pid <PID>   process id
        --ppid <PID>  parent process id
 -q, q, --quick-pid <PID>
                      process id (quick mode)
 -s, --sid <session>  session id
 -t, t, --tty <tty>   terminal
 -u, U, --user <UID>  effective user id or name
 -U, --User <UID>     real user id or name

  The selection options take as their argument either:
    a comma-separated list e.g. '-u root,nobody' or
    a blank-separated list e.g. '-p 123 4567'

For more details see ps(1).
"#
    );
}

fn print_output_help() {
    print!(
        r#"
Usage:
 ps [options]

Output formats:
 -D <format>          date format for lstart
 -F                   extra full
 -f                   full-format, including command lines
  f, --forest         ascii art process tree
 -H                   show process hierarchy
 -j                   jobs format
  j                   BSD job control format
 -l                   long format
  l                   BSD long format
 -M, Z                add security data (for SELinux)
 -O <format>          preloaded with default columns
  O <format>          as -O, with BSD personality
 -o, o, --format <format>
                      user-defined format
  -P                  add psr column
  s                   signal format
  u                   user-oriented format
  v                   virtual memory format
  X                   register format
 -y                   do not show flags, show rss vs. addr (used with -l)
     --context        display security context (for SELinux)
     --headers        repeat header lines, one per page
     --no-headers     do not print header at all
     --cols, --columns, --width <num>
                      set screen width
     --rows, --lines <num>
                      set screen height
     --signames       display signal masks using signal names

Container columns (use with -o):
 ctid                 container ID (short format)
 pod                  Kubernetes Pod name
 ns                   Kubernetes Namespace

Note: Container metadata may require elevated privileges.
      Run with sudo for complete information.

For more details see ps(1).
"#
    );
}

fn print_threads_help() {
    print!(
        r#"
Usage:
 ps [options]

Show threads:
  H                   as if they were processes
 -L                   possibly with LWP and NLWP columns
 -m, m                after processes
 -T                   possibly with SPID column

For more details see ps(1).
"#
    );
}

fn print_misc_help() {
    print!(
        r#"
Usage:
 ps [options]

Miscellaneous options:
 -c                   show scheduling class with -l option
  c                   show true command name
  e                   show the environment after command
  k,    --sort        specify sort order as: [+|-]key[,[+|-]key[,...]]
  L                   show format specifiers
  n                   display numeric uid and wchan
  S,    --cumulative  include some dead child process data
 -y                   do not show flags, show rss (only with -l)
 -V, V, --version     display version information and exit
 -w, w                unlimited output width

        --help <simple|list|output|threads|misc|all>
                      display help and exit

Container filtering options:
     --container <CTID>
                      select by container ID
     --pod <POD>      select by Kubernetes Pod name
     --namespace <NS> select by Kubernetes Namespace
     --no-container   disable container awareness (reduce overhead)

Container awareness control:
  The container awareness feature can be enabled via:
    - Environment variable: RPROCPS_CONTAINER_AWARE=1
    - Configuration file: container_aware = true
  Use --no-container to explicitly disable container awareness.

Note: Container metadata may require elevated privileges.
      Run with sudo for complete information.

For more details see ps(1).
"#
    );
}

fn print_all_help() {
    print!(
        r#"
Usage:
 ps [options]

Basic options:
 -A, -e               all processes
 -a                   all with tty, except session leaders
  a                   all with tty, including other users
 -d                   all except session leaders
 -N, --deselect       negate selection
  r                   only running processes
  T                   all processes on this terminal
  x                   processes without controlling ttys

Selection by list:
 -C <command>         command name
 -G, --Group <GID>    real group id or name
 -g, --group <group>  session or effective group name
 -p, p, --pid <PID>   process id
        --ppid <PID>  parent process id
 -q, q, --quick-pid <PID>
                      process id (quick mode)
 -s, --sid <session>  session id
 -t, t, --tty <tty>   terminal
 -u, U, --user <UID>  effective user id or name
 -U, --User <UID>     real user id or name

  The selection options take as their argument either:
    a comma-separated list e.g. '-u root,nobody' or
    a blank-separated list e.g. '-p 123 4567'

Output formats:
 -D <format>          date format for lstart
 -F                   extra full
 -f                   full-format, including command lines
  f, --forest         ascii art process tree
 -H                   show process hierarchy
 -j                   jobs format
  j                   BSD job control format
 -l                   long format
  l                   BSD long format
 -M, Z                add security data (for SELinux)
 -O <format>          preloaded with default columns
  O <format>          as -O, with BSD personality
 -o, o, --format <format>
                      user-defined format
  -P                  add psr column
  s                   signal format
  u                   user-oriented format
  v                   virtual memory format
  X                   register format
 -y                   do not show flags, show rss vs. addr (used with -l)
     --context        display security context (for SELinux)
     --headers        repeat header lines, one per page
     --no-headers     do not print header at all
     --cols, --columns, --width <num>
                      set screen width
     --rows, --lines <num>
                      set screen height
     --signames       display signal masks using signal names

Show threads:
  H                   as if they were processes
 -L                   possibly with LWP and NLWP columns
 -m, m                after processes
 -T                   possibly with SPID column

Miscellaneous options:
 -c                   show scheduling class with -l option
  c                   show true command name
  e                   show the environment after command
  k,    --sort        specify sort order as: [+|-]key[,[+|-]key[,...]]
  L                   show format specifiers
  n                   display numeric uid and wchan
  S,    --cumulative  include some dead child process data
 -y                   do not show flags, show rss (only with -l)
 -V, V, --version     display version information and exit
 -w, w                unlimited output width

        --help <simple|list|output|threads|misc|all>
                      display help and exit

Container options:
     --container <CTID>
                      select by container ID
     --pod <POD>      select by Kubernetes Pod name
     --namespace <NS> select by Kubernetes Namespace
     --no-container   disable container awareness (reduce overhead)

Container awareness control:
  The container awareness feature can be enabled via:
    - Environment variable: RPROCPS_CONTAINER_AWARE=1
    - Configuration file: container_aware = true
  Use --no-container to explicitly disable container awareness.

Container columns (use with -o):
 ctid                 container ID (short format)
 pod                  Kubernetes Pod name
 ns                   Kubernetes Namespace

Note: Container metadata may require elevated privileges.
      Run with sudo for complete information.

For more details see ps(1).
"#
    );
}

/// 打印版本信息
pub fn print_version() {
    println!("ps from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

/// 打印格式说明符列表
pub fn print_format_specifiers() {
    // 输出与原生 ps L 完全一致的格式说明符列表
    print!(
        r#"%cpu         %CPU    
%mem         %MEM    
_left        LLLLLLLL
_left2       L2L2L2L2
_right       RRRRRRRR
_right2      R2R2R2R2
_unlimited   U       
_unlimited2  U2      
ag_id        AGID    
ag_nice      AGNI    
args         COMMAND 
atime        TIME    
blocked      BLOCKED 
bsdstart     START   
bsdtime      TIME    
c            C       
caught       CAUGHT  
cgname       CGNAME  
cgroup       CGROUP  
cgroupns     CGROUPNS
class        CLS     
cls          CLS     
cmd          CMD     
comm         COMMAND 
command      COMMAND 
context      CONTEXT 
cp           CP      
cpuid        CPUID   
cputime      TIME    
cputimes     TIME    
cuc          %CUC    
cuu          %CUU    
drs          DRS     
dsiz         DSIZ    
egid         EGID    
egroup       EGROUP  
eip          EIP     
esp          ESP     
etime        ELAPSED 
etimes       ELAPSED 
euid         EUID    
euser        EUSER   
exe          EXE     
f            F       
fgid         FGID    
fgroup       FGROUP  
flag         F       
flags        F       
fname        COMMAND 
fsgid        FSGID   
fsgroup      FSGROUP 
fsuid        FSUID   
fsuser       FSUSER  
fuid         FUID    
fuser        FUSER   
gid          GID     
group        GROUP   
ignored      IGNORED 
intpri       PRI     
ipcns        IPCNS   
label        LABEL   
lastcpu      C       
lim          LIM     
longtname    TTY     
lsession     SESSION 
lstart       STARTED 
luid         LUID    
lwp          LWP     
lxc          LXC     
m_drs        DRS     
m_size       SIZE    
m_trs        TRS     
machine      MACHINE 
maj_flt      MAJFL   
majflt       MAJFLT  
min_flt      MINFL   
minflt       MINFLT  
mntns        MNTNS   
netns        NETNS   
ni           NI      
nice         NI      
nlwp         NLWP    
numa         NUMA    
oom          OOM     
oomadj       OOMADJ  
opri         PRI     
ouid         OWNER   
pagein       PAGEIN  
pcpu         %CPU    
pending      PENDING 
pgid         PGID    
pgrp         PGRP    
pid          PID     
pidns        PIDNS   
pmem         %MEM    
policy       POL     
ppid         PPID    
pri          PRI     
pri_api      API     
pri_bar      BAR     
pri_baz      BAZ     
pri_foo      FOO     
priority     PRI     
psr          PSR     
pss          PSS     
rbytes       RBYTES  
rchars       RCHARS  
rgid         RGID    
rgroup       RGROUP  
rops         ROPS    
rss          RSS     
rssize       RSS     
rsz          RSZ     
rtprio       RTPRIO  
ruid         RUID    
ruser        RUSER   
s            S       
sched        SCH     
seat         SEAT    
sess         SESS    
session      SESS    
sgi_p        P       
sgi_rss      RSS     
sgid         SGID    
sgroup       SGROUP  
sid          SID     
sig          PENDING 
sig_block    BLOCKED 
sig_catch    CATCHED 
sig_ignore   IGNORED 
sig_pend     SIGNAL  
sigcatch     CAUGHT  
sigignore    IGNORED 
sigmask      BLOCKED 
size         SIZE    
slice        SLICE   
spid         SPID    
stackp       STACKP  
start        STARTED 
start_stack  STACKP  
start_time   START   
stat         STAT    
state        S       
stime        STIME   
suid         SUID    
supgid       SUPGID  
supgrp       SUPGRP  
suser        SUSER   
svgid        SVGID   
svgroup      SVGROUP 
svuid        SVUID   
svuser       SVUSER  
sz           SZ      
tgid         TGID    
thcount      THCNT   
tid          TID     
time         TIME    
timens       TIMENS  
times        TIME    
tname        TTY     
tpgid        TPGID   
trs          TRS     
trss         TRSS    
tsig         PENDING 
tsiz         TSIZ    
tt           TT      
tty          TT      
tty4         TTY     
tty8         TTY     
ucmd         CMD     
ucomm        COMMAND 
uid          UID     
uid_hack     UID     
uname        USER    
unit         UNIT    
user         USER    
userns       USERNS  
uss          USS     
util         C       
utsns        UTSNS   
uunit        UUNIT   
vsize        VSZ     
vsz          VSZ     
wbytes       WBYTES  
wcbytes      WCBYTES 
wchan        WCHAN   
wchars       WCHARS  
wname        WCHAN   
wops         WOPS    
zone         ZONE    
"#
    );
}
