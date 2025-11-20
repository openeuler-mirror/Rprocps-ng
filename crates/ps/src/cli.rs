//! ps 命令行解析模块：兼容 procps-ng 的 GNU 与 BSD 语义
//!
//! 解析分两阶段：
//! - 原始 argv 扫描（GNU 风格短/长选项及其列表参数）
//! - BSD 风格额外参数串解析（`extras`），含标志位与列表收集
//!
//! 设计目标：
//! - 兼容性优先：行为与上游完全一致（包含边界与错误路径）
//! - 忠实重构：保留同等算法与状态位，便于对照与维护
//! - 可测试性：拆分函数、便于编写针对性单元测试
use clap::Parser;

// Clap 定义：收集 ps 的命令行选项与位置参数（extras）
#[derive(Clone, Debug, Parser)]
#[command(name = "ps", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    #[arg(short = 'h', long = "help", value_name = "section", num_args = 0..=1, default_missing_value = "UPSTREAM")]
    pub help: Option<String>,
    #[arg(short = 'V', long = "version")]
    pub version: bool,
    #[arg(short = 'A')]
    pub all_a: bool,
    #[arg(short = 'e')]
    pub all_e: bool,
    #[arg(short = 'a')]
    pub opt_a: bool,
    #[arg(short = 'd')]
    pub opt_d: bool,
    #[arg(short = 'N', long = "deselect")]
    pub deselect: bool,
    #[arg(
        short = 'C',
        value_name = "command",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_comm: Vec<String>,
    #[arg(
        short = 'G',
        long = "Group",
        value_name = "GID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_rgid: Vec<String>,
    #[arg(
        short = 'g',
        long = "group",
        value_name = "group",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_group: Vec<String>,
    #[arg(short = 'p', long = "pid", value_name = "PID", num_args = 1.., value_delimiter = ',')]
    pub by_pid: Vec<i32>,
    #[arg(long = "ppid", value_name = "PPID", num_args = 1.., value_delimiter = ',')]
    pub by_ppid: Vec<i32>,
    #[arg(short = 'q', long = "quick-pid", value_name = "PID", num_args = 1.., value_delimiter = ',')]
    pub quick_pid: Vec<i32>,
    #[arg(short = 's', long = "sid", value_name = "session", num_args = 1.., value_delimiter = ',')]
    pub by_sid: Vec<i32>,
    #[arg(
        short = 'u',
        long = "user",
        value_name = "UID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_euid: Vec<String>,
    #[arg(
        short = 'U',
        long = "User",
        value_name = "UID",
        num_args = 1,
        value_delimiter = ','
    )]
    pub by_ruid: Vec<String>,
    #[arg(short = 't', long = "tty", value_name = "tty", num_args = 1.., value_delimiter = ',')]
    pub by_tty: Vec<String>,
    #[arg(
        short = 'k',
        long = "sort",
        value_name = "key",
        num_args = 1,
        value_delimiter = ',',
        allow_hyphen_values = true
    )]
    pub sort_keys: Vec<String>,
    // 位置参数（BSD 语义下的自由标记/列表），原样收集，后续在 `parse_bsd_tokens` 处理中解析
    #[arg()]
    pub extras: Vec<String>,
    // 以下为内部状态位（非直接从命令行解析），用于精确复刻上游行为
    #[clap(skip)]
    pub a_positional: bool,
    #[clap(skip)]
    pub r_positional: bool,
    #[clap(skip)]
    pub t_positional: bool,
    #[clap(skip)]
    pub x_positional: bool,
    #[clap(skip)]
    pub unsupported_bsd: bool,
    #[clap(skip)]
    pub p_blank_list: bool,
    #[clap(skip)]
    pub ppid_blank_list: bool,
    #[clap(skip)]
    pub q_blank_list: bool,
    #[clap(skip)]
    pub q_used_count: i32,
    #[clap(skip)]
    pub q_bsd_personality: bool,
    #[clap(skip)]
    pub sid_blank_list: bool,
    #[clap(skip)]
    pub tty_blank_list: bool,
    #[clap(skip)]
    pub t_bsd_personality: bool,
    #[clap(skip)]
    pub u_bsd_personality: bool,
    #[clap(skip)]
    pub h_threads: bool,
    // `-L` 为 clap 选项；`l_threads` 为实效位（进入线程视角）
    #[arg(short = 'L')]
    pub threads_l: bool,
    #[clap(skip)]
    pub l_threads: bool,
    #[arg(short = 'm')]
    pub threads_m: bool,
    #[arg(short = 'T')]
    pub threads_t_cap: bool,
    #[clap(skip)]
    pub user_blank_list: bool,
    #[arg(short = 'l')]
    pub opt_long_l: bool,
    #[arg(short = 'c')]
    pub opt_c_sched: bool,
    // BSD 长格式人格位：一旦成立，最终会启用 `-l` 等效效果
    #[clap(skip)]
    pub bsd_long_personality: bool,
    #[clap(skip)]
    pub true_command_name: bool,
    #[clap(skip)]
    pub env_after_command: bool,
    #[clap(skip)]
    pub show_format_specifiers: bool,
    #[clap(skip)]
    pub show_numeric_uid_wchan: bool,
    #[clap(skip)]
    pub s_bsd_personality: bool,
    #[arg(short = 'S', long = "cumulative")]
    pub cumulative_s: bool,
}

pub fn parse() -> Cli {
    // 入口：调用 clap 收集原始选项，再分阶段解析
    // - 先启用 `-L` 的线程模式位
    // - `parse_raw_args`：扫描原始 `argv`，处理带列表的 GNU 选项
    // - `parse_bsd_tokens`：解析 `extras` 的 BSD 语义（标志与列表）
    // - 若命中 BSD 长格式人格，补齐 `-l` 行为以保持兼容
    let mut c = Cli::parse();
    let raw: Vec<String> = std::env::args().collect();
    if c.threads_l {
        c.l_threads = true;
    }
    parse_raw_args(&mut c, &raw);
    parse_bsd_tokens(&mut c);
    if c.bsd_long_personality {
        c.opt_long_l = true;
    }
    c
}

fn parse_raw_args(c: &mut Cli, raw: &[String]) {
    let mut i = 0usize;
    while i < raw.len() {
        if raw[i] == "-p" || raw[i] == "--pid" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |_| {});
            if count >= 2 && !any_comma {
                c.p_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if raw[i] == "--ppid" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |_| {});
            if count >= 2 && !any_comma {
                c.ppid_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if raw[i] == "-s" || raw[i] == "--sid" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |tok| {
                for n in split_ints(tok) {
                    c.by_sid.push(n);
                }
            });
            if count >= 2 && !any_comma {
                c.sid_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if raw[i] == "-u" || raw[i] == "--user" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |tok| {
                for s in split_strs(tok) {
                    c.by_euid.push(s);
                }
            });
            if count >= 2 && !any_comma {
                c.user_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if raw[i] == "-U" || raw[i] == "--User" {
            let (_count, _any_comma, next_i) = scan_list_after(raw, i, |tok| {
                for s in split_strs(tok) {
                    c.by_ruid.push(s);
                }
            });
            i = next_i;
            continue;
        }
        if raw[i] == "-t" || raw[i] == "--tty" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |_| {});
            if count >= 2 && !any_comma {
                c.tty_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if raw[i] == "-q" || raw[i] == "--quick-pid" {
            let (count, any_comma, next_i) = scan_list_after(raw, i, |_| {});
            if count >= 2 && !any_comma {
                c.q_blank_list = true;
            }
            c.q_used_count += 1;
            i = next_i;
            continue;
        }
        i += 1;
    }
}

fn parse_bsd_tokens(c: &mut Cli) {
    let mut i = 0usize;
    while i < c.extras.len() {
        let s = c.extras[i].clone();
        let only_flags = all_chars_in(&s, BSD_FLAGS_BASE);
        if only_flags {
            for ch in s.chars() {
                let _ = apply_bsd_flag(ch, c);
            }
            i += 1;
            continue;
        }
        if s == "k" {
            i += 1;
            while i < c.extras.len() {
                let t = &c.extras[i];
                let is_flags = all_chars_in(t, BSD_FLAGS_FOR_K);
                if is_flags {
                    break;
                }
                for part in t.split(',') {
                    if part.is_empty() {
                        continue;
                    }
                    c.sort_keys.push(part.to_string());
                }
                i += 1;
            }
            continue;
        }
        if s.starts_with('k') && s.len() > 1 {
            let rest = &s[1..];
            for part in rest.split(',') {
                if part.is_empty() {
                    continue;
                }
                c.sort_keys.push(part.to_string());
            }
            i += 1;
            continue;
        }
        if handle_simple_bsd_token(&s, c) {
            i += 1;
            continue;
        }
        if s == "p" {
            c.p_blank_list = true;
            let (_count, _any_comma, next_i) =
                scan_extras_after(&c.extras, i, is_alpha_token, |tok| {
                    for n in split_ints(tok) {
                        c.by_pid.push(n);
                    }
                });
            i = next_i;
            continue;
        }
        if s == "q" {
            c.q_used_count += 1;
            c.q_bsd_personality = true;
            let mut item_count = 0usize;
            let (_tok_count, any_comma, next_i) =
                scan_extras_after(&c.extras, i, is_alpha_token, |tok| {
                    let ints = split_ints(tok);
                    item_count += ints.len();
                    for n in ints {
                        c.quick_pid.push(n);
                    }
                });
            if item_count >= 2 && !any_comma {
                c.q_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if s == "t" {
            c.t_bsd_personality = true;
            let (count, any_comma, next_i) =
                scan_extras_after(&c.extras, i, is_alpha_token, |tok| {
                    for part in split_strs(tok) {
                        let norm = if let Some(rest) = part.strip_prefix("/dev/") {
                            rest.to_string()
                        } else {
                            part
                        };
                        c.by_tty.push(norm);
                    }
                });
            if count >= 2 && !any_comma {
                c.tty_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if s == "U" {
            c.u_bsd_personality = true;
            let stop = |tok: &str| all_chars_in(tok, BSD_FLAGS_STOP_U);
            let (count, any_comma, next_i) = scan_extras_after(&c.extras, i, stop, |tok| {
                for s in split_strs(tok) {
                    c.by_euid.push(s);
                }
            });
            if count >= 2 && !any_comma {
                c.user_blank_list = true;
            }
            i = next_i;
            continue;
        }
        if handle_simple_bsd_token(&s, c) {
            i += 1;
            continue;
        }
        if is_alpha_token(&s) {
            let known = all_chars_in(&s, BSD_FLAGS_KNOWN);
            if !known {
                c.unsupported_bsd = true;
            }
        }
        i += 1;
    }
}

fn print_lines(lines: &[&str], stderr: bool) {
    if stderr {
        for l in lines {
            eprintln!("{}", l);
        }
    } else {
        for l in lines {
            println!("{}", l);
        }
    }
}

const HELP_USAGE_PREFIX: [&str; 4] = ["", "Usage:", " ps [options]", ""];

const HELP_MORE_DETAILS: &str = "For more details see ps(1).";

const HELP_BODY_UPSTREAM: &[&str] = &[
    " Try 'ps --help <simple|list|output|threads|misc|all>'",
    "  or 'ps --help <s|l|o|t|m|a>'",
    " for additional help text.",
    "",
];

const HELP_BODY_SIMPLE: &[&str] = &[
    "Basic options:",
    " -A, -e               all processes",
    " -a                   all with tty, except session leaders",
    "  a                   all with tty, including other users",
    " -d                   all except session leaders",
    " -N, --deselect       negate selection",
    "  r                   only running processes",
    "  T                   all processes on this terminal",
    "  x                   processes without controlling ttys",
    "",
];

const HELP_BODY_SELECTION: &[&str] = &[
    "Selection by list:",
    " -C <command>         command name",
    " -G, --Group <GID>    real group id or name",
    " -g, --group <group>  session or effective group name",
    " -p, p, --pid <PID>   process id",
    "        --ppid <PID>  parent process id",
    " -q, q, --quick-pid <PID>",
    "                      process id (quick mode)",
    " -s, --sid <session>  session id",
    " -t, t, --tty <tty>   terminal",
    " -u, U, --user <UID>  effective user id or name",
    " -U, --User <UID>     real user id or name",
    "",
];

const HELP_BODY_SELECTION_HINT: &[&str] = &[
    "  The selection options take as their argument either:",
    "    a comma-separated list e.g. '-u root,nobody' or",
    "    a blank-separated list e.g. '-p 123 4567'",
    "",
];

const HELP_BODY_OUTPUT: &[&str] = &[
    "Output formats:",
    " -D <format>          date format for lstart",
    " -F                   extra full",
    " -f                   full-format, including command lines",
    "  f, --forest         ascii art process tree",
    " -H                   show process hierarchy",
    " -j                   jobs format",
    "  j                   BSD job control format",
    " -l                   long format",
    "  l                   BSD long format",
    " -M, Z                add security data (for SELinux)",
    " -O <format>          preloaded with default columns",
    "  O <format>          as -O, with BSD personality",
    " -o, o, --format <format>",
    "                      user-defined format",
    "  -P                  add psr column",
    "  s                   signal format",
    "  u                   user-oriented format",
    "  v                   virtual memory format",
    "  X                   register format",
    " -y                   do not show flags, show rss vs. addr (used with -l)",
    "     --context        display security context (for SELinux)",
    "     --headers        repeat header lines, one per page",
    "     --no-headers     do not print header at all",
    "     --cols, --columns, --width <num>",
    "                      set screen width",
    "     --rows, --lines <num>",
    "                      set screen height",
    "     --signames       display signal masks using signal names",
    "",
];

const HELP_BODY_THREADS: &[&str] = &[
    "Show threads:",
    "  H                   as if they were processes",
    " -L                   possibly with LWP and NLWP columns",
    " -m, m                after processes",
    " -T                   possibly with SPID column",
    "",
];

const HELP_BODY_MISC: &[&str] = &[
    "Miscellaneous options:",
    " -c                   show scheduling class with -l option",
    "  c                   show true command name",
    "  e                   show the environment after command",
    "  k,    --sort        specify sort order as: [+|-]key[,[+|-]key[,...]]",
    "  L                   show format specifiers",
    "  n                   display numeric uid and wchan",
    "  S,    --cumulative  include some dead child process data",
    " -y                   do not show flags, show rss (only with -l)",
    " -V, V, --version     display version information and exit",
    " -w, w                unlimited output width",
    "",
    "        --help <simple|list|output|threads|misc|all>",
    "                      display help and exit",
    "",
];

fn scan_list_after<F>(raw: &[String], pos: usize, mut f: F) -> (usize, bool, usize)
where
    F: FnMut(&str),
{
    // 扫描某选项后的连续参数列表（遇到下一个以 '-' 开头的选项停止）
    // 返回：
    // - count：列表项数量（按空格分隔）
    // - any_comma：是否存在逗号（','），用于区分 BSD/GNU 两种列表语义
    // - next_i：扫描停止位置索引
    let mut i = pos + 1;
    let mut count = 0usize;
    let mut any_comma = false;
    while i < raw.len() && !raw[i].starts_with('-') {
        let tok = &raw[i];
        if tok.contains(',') {
            any_comma = true;
        }
        f(tok);
        count += 1;
        i += 1;
    }
    (count, any_comma, i)
}

fn scan_extras_after<F, P>(extras: &[String], pos: usize, stop: P, mut f: F) -> (usize, bool, usize)
where
    F: FnMut(&str),
    P: Fn(&str) -> bool,
{
    // 针对 BSD 的 `extras` 列表扫描：从 `pos+1` 开始，直到 `stop` 判断为真
    // 返回三元组同 `scan_list_after`，但停止由自定义谓词驱动
    let mut i = pos + 1;
    let mut count = 0usize;
    let mut any_comma = false;
    while i < extras.len() {
        let t = &extras[i];
        if stop(t) {
            break;
        }
        if t.contains(',') {
            any_comma = true;
        }
        f(t);
        count += 1;
        i += 1;
    }
    (count, any_comma, i)
}
// BSD 标志集合：
// - BASE：简单标志集合，可整串解析（如 "arTx"）
// - KNOWN：用于识别未知标志并标记 `unsupported_bsd`
// - FOR_K：`k` 排序的停止集合，遇到这些视为下一个标志串，停止解析排序键
// - STOP_U：`U` 列表的停止集合，遇到这些视为下一个标志串
const BSD_FLAGS_BASE: &[char] = &['a', 'r', 'T', 'x', 'c', 'e', 'n', 'S'];
const BSD_FLAGS_KNOWN: &[char] = &[
    'a', 'r', 'T', 'x', 'c', 'e', 'n', 'S', 'p', 'q', 't', 'U', 'H', 'm', 'l',
];
const BSD_FLAGS_FOR_K: &[char] = &[
    'a', 'r', 'T', 'x', 'c', 'e', 'H', 'm', 'l', 'p', 'q', 't', 'U',
];
const BSD_FLAGS_STOP_U: &[char] = &['a', 'r', 'T', 'x', 'p', 'q', 't', 'U'];

// 判断字符串所有字符均在集合内（用于快速识别标志串）
fn all_chars_in(s: &str, set: &[char]) -> bool {
    s.chars().all(|ch| set.contains(&ch))
}
// 判断 token 是否全是 ASCII 字母（用于决定是否作为停止条件）
fn is_alpha_token(tok: &str) -> bool {
    tok.chars().all(|ch| ch.is_ascii_alphabetic())
}
// 以逗号分隔并解析为整型列表（忽略空片段与解析失败）
fn split_ints(tok: &str) -> Vec<i32> {
    let mut out = Vec::new();
    for part in tok.split(',') {
        if part.is_empty() {
            continue;
        }
        if let Ok(n) = part.parse::<i32>() {
            out.push(n);
        }
    }
    out
}
// 以逗号分隔并返回非空字符串列表
fn split_strs(tok: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in tok.split(',') {
        if part.is_empty() {
            continue;
        }
        out.push(part.to_string());
    }
    out
}

/// 应用单字符 BSD 标志到内部状态位
/// 返回是否成功识别该标志（未知标志返回 false）
fn apply_bsd_flag(ch: char, c: &mut Cli) -> bool {
    match ch {
        'a' => c.a_positional = true,
        'r' => c.r_positional = true,
        'T' => c.t_positional = true,
        'x' => c.x_positional = true,
        'c' => c.true_command_name = true,
        'e' => c.env_after_command = true,
        'n' => c.show_numeric_uid_wchan = true,
        'S' => {
            c.cumulative_s = true;
            c.s_bsd_personality = true
        } // 组合效果：累计 + BSD 人格
        'H' => c.h_threads = true,
        'L' => c.show_format_specifiers = true,
        'l' => c.bsd_long_personality = true,
        'm' => c.threads_m = true,
        _ => return false,
    }
    true
}

/// 处理单 token 的 BSD 简单标志（限定集合）：
/// "a"|"r"|"T"|"x"|"c"|"e"|"n"|"S"|"H"|"L"|"l"|"m"
fn handle_simple_bsd_token(s: &str, c: &mut Cli) -> bool {
    match s {
        "a" | "r" | "T" | "x" | "c" | "e" | "n" | "S" | "H" | "L" | "l" | "m" => {
            if let Some(ch) = s.chars().next() {
                let _ = apply_bsd_flag(ch, c);
            }
            true
        }
        _ => false,
    }
}

pub fn print_upstream_help() {
    // 打印与上游一致的帮助信息（标准输出）
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_UPSTREAM, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_upstream_help_stderr() {
    // 打印与上游一致的帮助信息（标准错误），用于错误路径提示
    print_lines(&HELP_USAGE_PREFIX, true);
    print_lines(HELP_BODY_UPSTREAM, true);
    print_lines(&[HELP_MORE_DETAILS], true);
}

pub fn print_help_simple() {
    // 上游 `--help simple`（或 `-s`）的内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SIMPLE, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_list() {
    // 上游 `--help list`（或 `-l`）的内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SELECTION, false);
    print_lines(HELP_BODY_SELECTION_HINT, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_output() {
    // 上游 `--help output`（或 `-o`）的内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_OUTPUT, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_threads() {
    // 上游 `--help threads`（或 `-t`）的内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_THREADS, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_misc() {
    // 上游 `--help misc`（或 `-m`）的内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_MISC, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_help_all() {
    // 上游 `--help all` 的聚合内容
    print_lines(&HELP_USAGE_PREFIX, false);
    print_lines(HELP_BODY_SIMPLE, false);
    print_lines(HELP_BODY_SELECTION, false);
    print_lines(HELP_BODY_SELECTION_HINT, false);
    print_lines(HELP_BODY_OUTPUT, false);
    print_lines(HELP_BODY_THREADS, false);
    print_lines(HELP_BODY_MISC, false);
    print_lines(&[HELP_MORE_DETAILS], false);
}

pub fn print_upstream_version() {
    // 按上游格式打印版本信息
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

pub fn print_format_specifiers() {
    // 打印上游 `ps --help -L` 的格式说明映射（代码→列名）
    const FORMAT_SPECIFIERS: &[(&str, &str)] = &[
        ("%cpu", "%CPU"),
        ("%mem", "%MEM"),
        ("_left", "LLLLLLLL"),
        ("_left2", "L2L2L2L2"),
        ("_right", "RRRRRRRR"),
        ("_right2", "R2R2R2R2"),
        ("_unlimited", "U"),
        ("_unlimited2", "U2"),
        ("ag_id", "AGID"),
        ("ag_nice", "AGNI"),
        ("args", "COMMAND"),
        ("atime", "TIME"),
        ("blocked", "BLOCKED"),
        ("bsdstart", "START"),
        ("bsdtime", "TIME"),
        ("c", "C"),
        ("caught", "CAUGHT"),
        ("cgname", "CGNAME"),
        ("cgroup", "CGROUP"),
        ("cgroupns", "CGROUPNS"),
        ("class", "CLS"),
        ("cls", "CLS"),
        ("cmd", "CMD"),
        ("comm", "COMMAND"),
        ("command", "COMMAND"),
        ("context", "CONTEXT"),
        ("cp", "CP"),
        ("cpuid", "CPUID"),
        ("cputime", "TIME"),
        ("cputimes", "TIME"),
        ("cuc", "%CUC"),
        ("cuu", "%CUU"),
        ("docker", "DOCKER"),
        ("drs", "DRS"),
        ("dsiz", "DSIZ"),
        ("egid", "EGID"),
        ("egroup", "EGROUP"),
        ("eip", "EIP"),
        ("environ", "ENVIRONM"),
        ("esp", "ESP"),
        ("etime", "ELAPSED"),
        ("etimes", "ELAPSED"),
        ("euid", "EUID"),
        ("euser", "EUSER"),
        ("exe", "EXE"),
        ("f", "F"),
        ("fds", "FDS"),
        ("fgid", "FGID"),
        ("fgroup", "FGROUP"),
        ("flag", "F"),
        ("flags", "F"),
        ("fname", "COMMAND"),
        ("fsgid", "FSGID"),
        ("fsgroup", "FSGROUP"),
        ("fsuid", "FSUID"),
        ("fsuser", "FSUSER"),
        ("fuid", "FUID"),
        ("fuser", "FUSER"),
        ("gid", "GID"),
        ("group", "GROUP"),
        ("htprv", "HTPRV"),
        ("htshr", "HTSHR"),
        ("ignored", "IGNORED"),
        ("intpri", "PRI"),
        ("ipcns", "IPCNS"),
        ("label", "LABEL"),
        ("lastcpu", "C"),
        ("lim", "LIM"),
        ("longtname", "TTY"),
        ("lsession", "SESSION"),
        ("lstart", "STARTED"),
        ("luid", "LUID"),
        ("lwp", "LWP"),
        ("lxc", "LXC"),
        ("m_drs", "DRS"),
        ("m_size", "SIZE"),
        ("m_trs", "TRS"),
        ("machine", "MACHINE"),
        ("maj_flt", "MAJFL"),
        ("majflt", "MAJFLT"),
        ("min_flt", "MINFL"),
        ("minflt", "MINFLT"),
        ("mntns", "MNTNS"),
        ("netns", "NETNS"),
        ("ni", "NI"),
        ("nice", "NI"),
        ("nlwp", "NLWP"),
        ("numa", "NUMA"),
        ("oom", "OOM"),
        ("oomadj", "OOMADJ"),
        ("opri", "PRI"),
        ("ouid", "OWNER"),
        ("pagein", "PAGEIN"),
        ("pcap", "PCAP"),
        ("pcaps", "PCAPS"),
        ("pcpu", "%CPU"),
        ("pending", "PENDING"),
        ("pgid", "PGID"),
        ("pgrp", "PGRP"),
        ("pid", "PID"),
        ("pidns", "PIDNS"),
        ("pmem", "%MEM"),
        ("policy", "POL"),
        ("ppid", "PPID"),
        ("pri", "PRI"),
        ("pri_api", "API"),
        ("pri_bar", "BAR"),
        ("pri_baz", "BAZ"),
        ("pri_foo", "FOO"),
        ("priority", "PRI"),
        ("psr", "PSR"),
        ("pss", "PSS"),
        ("rbytes", "RBYTES"),
        ("rchars", "RCHARS"),
        ("rgid", "RGID"),
        ("rgroup", "RGROUP"),
        ("rops", "ROPS"),
        ("rss", "RSS"),
        ("rssize", "RSS"),
        ("rsz", "RSZ"),
        ("rtprio", "RTPRIO"),
        ("ruid", "RUID"),
        ("ruser", "RUSER"),
        ("s", "S"),
        ("sched", "SCH"),
        ("seat", "SEAT"),
        ("sess", "SESS"),
        ("session", "SESS"),
        ("sgi_p", "P"),
        ("sgi_rss", "RSS"),
        ("sgid", "SGID"),
        ("sgroup", "SGROUP"),
        ("sid", "SID"),
        ("sig", "PENDING"),
        ("sig_block", "BLOCKED"),
        ("sig_catch", "CATCHED"),
        ("sig_ignore", "IGNORED"),
        ("sig_pend", "SIGNAL"),
        ("sigcatch", "CAUGHT"),
        ("sigignore", "IGNORED"),
        ("sigmask", "BLOCKED"),
        ("size", "SIZE"),
        ("slice", "SLICE"),
        ("spid", "SPID"),
        ("stackp", "STACKP"),
        ("start", "STARTED"),
        ("start_stack", "STACKP"),
        ("start_time", "START"),
        ("stat", "STAT"),
        ("state", "S"),
        ("stime", "STIME"),
        ("suid", "SUID"),
        ("supgid", "SUPGID"),
        ("supgrp", "SUPGRP"),
        ("suser", "SUSER"),
        ("svgid", "SVGID"),
        ("svgroup", "SVGROUP"),
        ("svuid", "SVUID"),
        ("svuser", "SVUSER"),
        ("sz", "SZ"),
        ("tgid", "TGID"),
        ("thcount", "THCNT"),
        ("tid", "TID"),
        ("time", "TIME"),
        ("timens", "TIMENS"),
        ("times", "TIME"),
        ("tname", "TTY"),
        ("tpgid", "TPGID"),
        ("trs", "TRS"),
        ("trss", "TRSS"),
        ("tsig", "PENDING"),
        ("tsiz", "TSIZ"),
        ("tt", "TT"),
        ("tty", "TT"),
        ("tty4", "TTY"),
        ("tty8", "TTY"),
        ("ucmd", "CMD"),
        ("ucomm", "COMMAND"),
        ("uid", "UID"),
        ("uid_hack", "UID"),
        ("uname", "USER"),
        ("unit", "UNIT"),
        ("user", "USER"),
        ("userns", "USERNS"),
        ("uss", "USS"),
        ("util", "C"),
        ("utsns", "UTSNS"),
        ("uunit", "UUNIT"),
        ("vsize", "VSZ"),
        ("vsz", "VSZ"),
        ("wbytes", "WBYTES"),
        ("wcbytes", "WCBYTES"),
        ("wchan", "WCHAN"),
        ("wchars", "WCHARS"),
        ("wname", "WCHAN"),
        ("wops", "WOPS"),
        ("zone", "ZONE"),
    ];
    for (code, header) in FORMAT_SPECIFIERS.iter() {
        println!("{:<12} {:<8}", code, header);
    }
}

#[cfg(test)]
fn empty_cli() -> Cli {
    Cli::parse_from(["ps"])
}

#[cfg(test)]
#[test]
fn test_apply_bsd_flag_sets_fields() {
    let mut c = empty_cli();
    assert!(apply_bsd_flag('S', &mut c));
    assert!(c.cumulative_s && c.s_bsd_personality);
    assert!(apply_bsd_flag('H', &mut c));
    assert!(c.h_threads);
    assert!(apply_bsd_flag('L', &mut c));
    assert!(c.show_format_specifiers);
    assert!(apply_bsd_flag('l', &mut c));
    assert!(c.bsd_long_personality);
    assert!(apply_bsd_flag('m', &mut c));
    assert!(c.threads_m);
    assert!(apply_bsd_flag('a', &mut c));
    assert!(c.a_positional);
    assert!(apply_bsd_flag('r', &mut c));
    assert!(c.r_positional);
    assert!(apply_bsd_flag('T', &mut c));
    assert!(c.t_positional);
    assert!(apply_bsd_flag('x', &mut c));
    assert!(c.x_positional);
    assert!(apply_bsd_flag('c', &mut c));
    assert!(c.true_command_name);
    assert!(apply_bsd_flag('e', &mut c));
    assert!(c.env_after_command);
    assert!(apply_bsd_flag('n', &mut c));
    assert!(c.show_numeric_uid_wchan);
}

#[cfg(test)]
#[test]
fn test_handle_simple_bsd_token_true_false() {
    let mut c = empty_cli();
    for t in ["a", "r", "T", "x", "c", "e", "n", "S", "H", "L", "l", "m"] {
        assert!(handle_simple_bsd_token(t, &mut c));
    }
    assert!(!handle_simple_bsd_token("Z", &mut c));
}

#[cfg(test)]
#[test]
fn test_parse_bsd_tokens_k_sort() {
    let mut c = empty_cli();
    c.extras = vec!["k".to_string(), "pid,-ppid".to_string()];
    parse_bsd_tokens(&mut c);
    assert_eq!(c.sort_keys, vec!["pid", "-ppid"]);

    let mut c2 = empty_cli();
    c2.extras = vec!["kpid,-ppid".to_string()];
    parse_bsd_tokens(&mut c2);
    assert_eq!(c2.sort_keys, vec!["pid", "-ppid"]);
}

#[cfg(test)]
#[test]
fn test_parse_raw_args_blank_lists_and_values() {
    let raw = vec![
        "ps".to_string(),
        "-p".to_string(),
        "1".to_string(),
        "2".to_string(),
        "--ppid".to_string(),
        "3".to_string(),
        "4".to_string(),
        "-q".to_string(),
        "5".to_string(),
        "6".to_string(),
        "-s".to_string(),
        "100".to_string(),
        "101".to_string(),
        "-u".to_string(),
        "root".to_string(),
        "daemon".to_string(),
        "-t".to_string(),
        "tty1".to_string(),
        "tty2".to_string(),
    ];
    let mut c = empty_cli();
    parse_raw_args(&mut c, &raw);
    assert!(c.p_blank_list);
    assert!(c.ppid_blank_list);
    assert!(c.q_blank_list);
    assert_eq!(c.q_used_count, 1);
    assert!(c.sid_blank_list);
    assert!(c.user_blank_list);
    assert_eq!(c.by_sid, vec![100, 101]);
    assert_eq!(c.by_euid, vec!["root", "daemon"]);
    assert!(c.tty_blank_list);
}
