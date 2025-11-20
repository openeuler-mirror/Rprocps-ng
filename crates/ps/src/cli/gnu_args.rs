//! GNU 选项解析：扫描原始 argv 构建选择列表与错误标志
//!
//! 职责：
//! - 解析 `-p/--pid`、`--ppid`、`-s/--sid`、`-u/--user`、`-U/--User`、`-t/--tty`、`-q/--quick-pid`
//! - 检测空白列表错误路径（两项且无逗号）并设置对应标志
//! - 将列表项写入 CLI 状态用于后续选择与校验
//!
//! 兼容性：语法与错误提示触发条件保持与上游行为一致。
use super::{common::*, Cli};

pub(super) fn parse_raw_args(c: &mut Cli, raw: &[String]) {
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
