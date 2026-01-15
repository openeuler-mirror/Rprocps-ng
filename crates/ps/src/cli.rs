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

use clap::Parser;

/// ps 命令行参数
#[derive(Parser, Debug, Clone, Default)]
#[command(
    name = "ps",
    version,
    about = "report a snapshot of the current processes",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    // ==================== 基本选项 ====================
    /// 显示所有进程 (-A)
    #[arg(short = 'A')]
    pub all_a: bool,

    /// 显示所有进程 (-e)
    #[arg(short = 'e')]
    pub all_e: bool,

    /// 显示所有有 TTY 的进程（除会话领导者）(-a)
    #[arg(short = 'a')]
    pub all_with_tty: bool,

    /// 显示所有进程（除会话领导者）(-d)
    #[arg(short = 'd')]
    pub all_no_leaders: bool,

    /// 反向选择 (-N, --deselect)
    #[arg(short = 'N', long = "deselect")]
    pub deselect: bool,

    /// 显示当前终端的所有进程 (T)
    #[arg(short = 'T')]
    pub current_terminal: bool,

    // ==================== 列表选择选项 ====================
    /// 按命令名选择 (-C)
    #[arg(short = 'C', value_name = "command", value_delimiter = ',')]
    pub command: Vec<String>,

    /// 按真实组 ID 选择 (-G, --Group)
    #[arg(short = 'G', long = "Group", value_name = "GID", value_delimiter = ',')]
    pub real_group: Vec<String>,

    /// 按会话或有效组名选择 (-g, --group)
    #[arg(
        short = 'g',
        long = "group",
        value_name = "group",
        value_delimiter = ','
    )]
    pub effective_group: Vec<String>,

    /// 按进程 ID 选择 (-p, --pid)
    #[arg(short = 'p', long = "pid", value_name = "PID", value_delimiter = ',')]
    pub pid: Vec<i32>,

    /// 按父进程 ID 选择 (--ppid)
    #[arg(long = "ppid", value_name = "PID", value_delimiter = ',')]
    pub ppid: Vec<i32>,

    /// 快速模式按进程 ID 选择 (-q, --quick-pid)
    #[arg(
        short = 'q',
        long = "quick-pid",
        value_name = "PID",
        value_delimiter = ','
    )]
    pub quick_pid: Vec<i32>,

    /// 按会话 ID 选择 (-s, --sid)
    #[arg(
        short = 's',
        long = "sid",
        value_name = "session",
        value_delimiter = ','
    )]
    pub sid: Vec<i32>,

    /// 按终端选择 (-t, --tty)
    #[arg(short = 't', long = "tty", value_name = "tty", value_delimiter = ',')]
    pub tty: Vec<String>,

    /// 按有效用户 ID 选择 (-u, --user)
    #[arg(short = 'u', long = "user", value_name = "UID", value_delimiter = ',')]
    pub effective_user: Vec<String>,

    /// 按真实用户 ID 选择 (-U, --User)
    #[arg(short = 'U', long = "User", value_name = "UID", value_delimiter = ',')]
    pub real_user: Vec<String>,

    // ==================== 输出格式选项 ====================
    /// 额外完整格式 (-F)
    #[arg(short = 'F')]
    pub extra_full: bool,

    /// 完整格式 (-f)
    #[arg(short = 'f')]
    pub full: bool,

    /// 显示进程层级 (-H)
    #[arg(short = 'H')]
    pub hierarchy: bool,

    /// 作业格式 (-j)
    #[arg(short = 'j')]
    pub jobs: bool,

    /// 长格式 (-l)
    #[arg(short = 'l')]
    pub long: bool,

    /// 用户自定义格式 (-o, --format)
    #[arg(short = 'o', long = "format", value_name = "format")]
    pub format: Option<String>,

    /// 预加载默认列的自定义格式 (-O)
    #[arg(short = 'O', value_name = "format")]
    pub format_preload: Option<String>,

    // ==================== 线程显示选项 ====================
    /// 显示 LWP 和 NLWP 列 (-L)
    #[arg(short = 'L')]
    pub show_lwp: bool,

    /// 在进程后显示线程 (-m)
    #[arg(short = 'm')]
    pub show_threads: bool,

    // ==================== 杂项选项 ====================
    /// 与 -l 一起使用时显示调度类 (-c)
    #[arg(short = 'c')]
    pub show_class: bool,

    /// 指定排序顺序 (--sort)
    #[arg(long = "sort", value_name = "spec")]
    pub sort: Option<String>,

    /// 显示当前用户所有有 TTY 的进程，并改变输出格式 (-S)
    #[arg(short = 'S')]
    pub show_all_tty: bool,

    /// 包含已终止子进程数据 (--cumulative)
    #[arg(long = "cumulative")]
    pub cumulative: bool,

    /// 不打印表头 (--no-headers)
    #[arg(long = "no-headers")]
    pub no_headers: bool,

    /// 每页重复表头 (--headers)
    #[arg(long = "headers")]
    pub repeat_headers: bool,

    /// 设置屏幕宽度 (--cols, --columns, --width)
    #[arg(
        long = "cols",
        visible_alias = "columns",
        visible_alias = "width",
        value_name = "num"
    )]
    pub width: Option<usize>,

    /// 无限输出宽度 (-w)
    #[arg(short = 'w', action = clap::ArgAction::Count)]
    pub wide: u8,

    // ==================== 帮助和版本 ====================
    /// 显示帮助信息 (--help)
    #[arg(long = "help", value_name = "section", num_args = 0..=1, default_missing_value = "")]
    pub help: Option<String>,

    /// 显示版本信息 (-V, --version)
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 显示格式说明符 (L)
    #[arg(skip)]
    pub show_format_specifiers: bool,

    // ==================== BSD 风格选项（通过位置参数解析）====================
    /// BSD 风格参数
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub bsd_args: Vec<String>,

    // ==================== BSD 风格标志（解析后设置）====================
    /// BSD 风格 a: 显示所有有 TTY 的进程（包括其他用户）
    #[arg(skip)]
    pub bsd_all_with_tty: bool,

    /// BSD 风格 x: 显示没有控制终端的进程
    #[arg(skip)]
    pub bsd_no_tty: bool,

    /// BSD 风格 r: 只显示运行中的进程
    #[arg(skip)]
    pub bsd_running_only: bool,

    /// BSD 风格 u: 用户导向格式
    #[arg(skip)]
    pub bsd_user_format: bool,

    /// BSD 风格 f: ASCII 艺术进程树
    #[arg(skip)]
    pub bsd_forest: bool,

    /// BSD 风格 j: BSD 作业控制格式
    #[arg(skip)]
    pub bsd_jobs: bool,

    /// BSD 风格 l: BSD 长格式
    #[arg(skip)]
    pub bsd_long: bool,

    /// BSD 风格 s: 信号格式
    #[arg(skip)]
    pub bsd_signal: bool,

    /// BSD 风格 v: 虚拟内存格式
    #[arg(skip)]
    pub bsd_vm: bool,

    /// BSD 风格 H: 将线程显示为进程
    #[arg(skip)]
    pub bsd_threads_as_processes: bool,

    /// BSD 风格 c: 显示真实命令名
    #[arg(skip)]
    pub bsd_true_command: bool,

    /// BSD 风格 e: 在命令后显示环境变量
    #[arg(skip)]
    pub bsd_show_env: bool,

    /// BSD 风格 n: 显示数字 UID 和 WCHAN
    #[arg(skip)]
    pub bsd_numeric: bool,

    /// BSD 风格 k: 排序键
    #[arg(skip)]
    pub bsd_sort: Option<String>,

    /// BSD 风格 p: 按 PID 选择
    #[arg(skip)]
    pub bsd_pid: Vec<i32>,

    /// BSD 风格 t: 按终端选择
    #[arg(skip)]
    pub bsd_tty: Vec<String>,

    /// BSD 风格 U: 按用户选择
    #[arg(skip)]
    pub bsd_user: Vec<String>,

    /// BSD 风格 o: 自定义格式
    #[arg(skip)]
    pub bsd_format: Option<String>,

    /// BSD 风格 m: 显示线程
    #[arg(skip)]
    pub bsd_show_threads: bool,

    /// BSD 风格 w: 宽输出（用于 personality 检测）
    #[arg(skip)]
    pub bsd_wide: bool,
}

/// 解析命令行参数
pub fn parse() -> Cli {
    let mut cli = Cli::parse();
    parse_bsd_args(&mut cli);
    cli
}

/// 从参数列表解析（用于测试）
pub fn parse_from<I, T>(iter: I) -> Cli
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let mut cli = Cli::parse_from(iter);
    parse_bsd_args(&mut cli);
    cli
}

/// 解析 BSD 风格参数
fn parse_bsd_args(cli: &mut Cli) {
    for arg in cli.bsd_args.clone() {
        // 跳过以 - 开头的参数（已由 clap 处理）
        if arg.starts_with('-') {
            continue;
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
                'T' => cli.current_terminal = true,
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
                    }
                    break;
                }
                'p' => {
                    // 收集 PID
                    let rest: String = chars.collect();
                    if let Ok(pid) = rest.parse::<i32>() {
                        cli.bsd_pid.push(pid);
                    }
                    break;
                }
                't' => {
                    // 收集终端
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_tty.push(rest);
                    }
                    break;
                }
                'U' => {
                    // 收集用户
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_user.push(rest);
                    }
                    break;
                }
                'o' => {
                    // 收集格式
                    let rest: String = chars.collect();
                    if !rest.is_empty() {
                        cli.bsd_format = Some(rest);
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

For more details see ps(1).
"#
    );
}

/// 打印版本信息
pub fn print_version() {
    println!("ps from procps-ng {}", env!("CARGO_PKG_VERSION"));
}

/// 打印格式说明符列表
pub fn print_format_specifiers() {
    println!(
        r#"
Format specifiers:
 %cpu       %CPU    cpu utilization of the process
 %mem       %MEM    ratio of the process's resident set size
 args       COMMAND command with all its arguments
 c          C       processor utilization
 class      CLS     scheduling class of the process
 comm       COMMAND command name (only the executable name)
 etime      ELAPSED elapsed time since the process was started
 f          F       flags associated with the process
 gid        GID     group ID number
 group      GROUP   group name
 lwp        LWP     lwp (light weight process, or thread) ID
 ni         NI      nice value
 nlwp       NLWP    number of lwps (threads) in the process
 pgid       PGID    process group ID
 pid        PID     process ID number
 ppid       PPID    parent process ID
 pri        PRI     priority of the process
 psr        PSR     processor that process is currently assigned to
 rgid       RGID    real group ID
 rgroup     RGROUP  real group name
 rss        RSS     resident set size
 ruid       RUID    real user ID
 ruser      RUSER   real user name
 s          S       minimal state display
 sess       SESS    session ID
 sgi_p      P       processor that the process is currently executing on
 sid        SID     session ID
 size       SIZE    approximate amount of swap space
 start      STARTED time the command started
 stat       STAT    multi-character process state
 state      S       single-character process state
 stime      STIME   starting time or date of the process
 sz         SZ      size in physical pages of the core image
 time       TIME    cumulative CPU time
 tname      TTY     controlling tty (terminal)
 tty        TT      controlling tty (terminal)
 uid        UID     effective user ID
 uname      USER    effective user name
 user       USER    effective user name
 vsz        VSZ     virtual memory size of the process in KiB
 wchan      WCHAN   name of the kernel function in which the process is sleeping
"#
    );
}
