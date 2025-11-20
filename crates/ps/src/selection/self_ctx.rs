//! 自身上下文采集：获取当前进程的 TTY 与有效 UID
//!
//! 职责：
//! - 读取 `/proc` 信息，采集 `tty_nr`、TTY 名称与 `euid`
//! - 为选择层提供“同一 TTY”判断与权限相关信息
//!
//! 兼容性：采集字段与上游 `ps` 对齐，解析逻辑与缺省值处理一致。
use libproc;

#[derive(Clone, Debug)]
pub struct SelfCtx {
    pub tty_nr: i32,
    pub tty_name: Option<String>,
    pub euid: u32,
}

pub fn read_self_ctx() -> SelfCtx {
    let pid = std::process::id() as i32;
    let stat = libproc::read_proc_stat(pid).unwrap_or_default();
    let tty_nr = stat.tty_nr;
    let tty_name: Option<String> = libproc::read_proc_tty_name(pid).unwrap_or_default();
    let euid: u32 = match libproc::read_proc_status(pid) {
        Ok(s) => {
            let mut uid: u32 = 0;
            for line in s.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    let toks: Vec<&str> = rest.split_whitespace().collect();
                    if toks.len() >= 2 {
                        if let Ok(e) = toks[1].parse::<u32>() {
                            uid = e;
                        }
                    }
                    break;
                }
            }
            uid
        }
        Err(_) => 0,
    };
    SelfCtx {
        tty_nr,
        tty_name,
        euid,
    }
}
