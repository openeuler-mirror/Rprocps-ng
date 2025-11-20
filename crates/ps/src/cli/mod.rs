//! ps CLI 模块：解析与帮助输出
//!
//! 职责：
//! - 兼容 procps-ng 的 GNU 与 BSD 语义
//! - 两阶段解析：原始 argv 扫描 + BSD extras 解析
//! - 提供帮助与格式说明输出
//!
//! 结构：
//! - `common`：通用解析工具与常量
//! - `gnu_args`：GNU 风格选项及列表解析
//! - `bsd_extras`：BSD 标志与列表解析
//! - `help`：帮助与格式说明输出
//!
//! 接口：
//! - `Cli`：命令行状态结构体
//! - `parse()`：解析入口（先 raw 后 BSD）
//! - 重导出的 `print_*` 帮助函数
//!
//! 兼容性：保持输出与上游完全一致；解析顺序与错误路径严格复刻。
//! 测试：模块内提供单元测试覆盖关键解析路径与排序键处理。
use clap::Parser;

mod bsd_extras;
mod common;
mod gnu_args;
mod help;

use bsd_extras::parse_bsd_tokens;
#[cfg(test)]
use bsd_extras::{apply_bsd_flag, handle_simple_bsd_token};
use gnu_args::parse_raw_args;
pub use help::*;

/// ps 的命令行状态，兼容 GNU 与 BSD 语义；字段命名与行为保持与上游一致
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
    #[clap(skip)]
    pub deselect: bool,
    #[arg(short = 'N')]
    pub deselect_short: bool,
    #[arg(long = "deselect")]
    pub deselect_long: bool,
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
    #[arg()]
    pub extras: Vec<String>,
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

/// 解析入口：
/// - 调用 clap 收集原始参数
/// - `parse_raw_args` 解析 GNU 风格带列表选项
/// - `parse_bsd_tokens` 解析 BSD extras 与标志位
/// - 命中 BSD 长格式人格后补齐 `-l` 等效行为
pub fn parse() -> Cli {
    let mut c = Cli::parse();
    let raw: Vec<String> = std::env::args().collect();
    c.deselect = c.deselect_short || c.deselect_long;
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
