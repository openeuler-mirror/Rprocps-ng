//! BSD 扩展解析：解析 BSD 人格位与附加列表（`extras`）
//!
//! 职责：
//! - 解析单字符 BSD 标志并设置人格位开关
//! - 解析 `k` 排序键、`p/q/t/U` 等带列表的 BSD 语法
//! - 标志未知时设置 `unsupported_bsd` 并交由上层处理
//!
//! 兼容性：解析顺序与错误路径与上游一致，支持短/长别名与多标志组合。
use super::{common::*, Cli};

pub(super) fn apply_bsd_flag(ch: char, c: &mut Cli) -> bool {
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
        }
        'H' => c.h_threads = true,
        'L' => c.show_format_specifiers = true,
        'l' => c.bsd_long_personality = true,
        'm' => c.threads_m = true,
        _ => return false,
    }
    true
}

pub(super) fn handle_simple_bsd_token(s: &str, c: &mut Cli) -> bool {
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

pub(super) fn parse_bsd_tokens(c: &mut Cli) {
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
