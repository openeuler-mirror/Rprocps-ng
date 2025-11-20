//! TTY 工具：TTY 名称归一化与可用 TTY 集维护
//!
//! 职责：
//! - 显示友好的 TTY 名称：去除 `/dev/` 前缀，与上游一致显示未知为 `?`
//! - 维护已见 TTY 的有序集合，用于帮助 `selection` 校验与输出对齐

pub fn tty_display(name: &Option<String>) -> String {
    match name {
        Some(s) => {
            if let Some(rest) = s.strip_prefix("/dev/") {
                rest.to_string()
            } else {
                s.clone()
            }
        }
        None => "?".to_string(),
    }
}

pub fn update_available_ttys(tty: &String, available_ttys: &mut Vec<String>) {
    if tty != "?" && available_ttys.binary_search(tty).is_err() {
        available_ttys.push(tty.clone());
        available_ttys.sort_unstable();
    }
}
