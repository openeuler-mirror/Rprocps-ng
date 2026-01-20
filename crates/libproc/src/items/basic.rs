//! 基本进程信息 Items

use crate::item::{Item, ItemId};
use crate::process_data::ProcessData;
use crate::Result;

/// 进程 ID
pub struct Pid;

impl Item for Pid {
    const ID: ItemId = ItemId::Pid;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        Ok(data.pid)
    }
}

/// 父进程 ID
pub struct Ppid;

impl Item for Ppid {
    const ID: ItemId = ItemId::Ppid;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.ppid)
    }
}

/// 进程命令名（来自 /proc/\[pid\]/comm）
pub struct Comm;

impl Item for Comm {
    const ID: ItemId = ItemId::Comm;
    type Value = String;

    fn extract(data: &ProcessData) -> Result<String> {
        let comm = data.comm()?;
        Ok(comm.clone())
    }
}

/// 进程命令行（来自 /proc/\[pid\]/cmdline）
pub struct Cmdline;

impl Item for Cmdline {
    const ID: ItemId = ItemId::Cmdline;
    type Value = Vec<String>;

    fn extract(data: &ProcessData) -> Result<Vec<String>> {
        let cmdline = data.cmdline()?;
        Ok(cmdline.clone())
    }
}

/// 进程环境变量（来自 /proc/\[pid\]/environ）
pub struct Environ;

impl Item for Environ {
    const ID: ItemId = ItemId::Environ;
    type Value = Vec<String>;

    fn extract(data: &ProcessData) -> Result<Vec<String>> {
        let environ = data.environ()?;
        Ok(environ.clone())
    }
}

/// 进程状态
pub struct State;

impl Item for State {
    const ID: ItemId = ItemId::State;
    type Value = char;

    fn extract(data: &ProcessData) -> Result<char> {
        let stat = data.stat()?;
        Ok(stat.state)
    }
}

/// 会话 ID
pub struct Session;

impl Item for Session {
    const ID: ItemId = ItemId::Session;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.session)
    }
}

/// 进程组 ID
pub struct Pgrp;

impl Item for Pgrp {
    const ID: ItemId = ItemId::Pgrp;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.pgrp)
    }
}

/// 终端号
pub struct TtyNr;

impl Item for TtyNr {
    const ID: ItemId = ItemId::TtyNr;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.tty_nr)
    }
}

/// 终端进程组 ID
pub struct Tpgid;

impl Item for Tpgid {
    const ID: ItemId = ItemId::Tpgid;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.tpgid)
    }
}

/// 进程标志
pub struct Flags;

impl Item for Flags {
    const ID: ItemId = ItemId::Flags;
    type Value = u32;

    fn extract(data: &ProcessData) -> Result<u32> {
        let stat = data.stat()?;
        Ok(stat.flags)
    }
}

/// 优先级
pub struct Priority;

impl Item for Priority {
    const ID: ItemId = ItemId::Priority;
    type Value = i64;

    fn extract(data: &ProcessData) -> Result<i64> {
        let stat = data.stat()?;
        Ok(stat.priority)
    }
}

/// Nice 值
pub struct Nice;

impl Item for Nice {
    const ID: ItemId = ItemId::Nice;
    type Value = i64;

    fn extract(data: &ProcessData) -> Result<i64> {
        let stat = data.stat()?;
        Ok(stat.nice)
    }
}

/// 线程数
pub struct NumThreads;

impl Item for NumThreads {
    const ID: ItemId = ItemId::NumThreads;
    type Value = i64;

    fn extract(data: &ProcessData) -> Result<i64> {
        let stat = data.stat()?;
        Ok(stat.num_threads)
    }
}

/// 处理器编号
pub struct Processor;

impl Item for Processor {
    const ID: ItemId = ItemId::Processor;
    type Value = i32;

    fn extract(data: &ProcessData) -> Result<i32> {
        let stat = data.stat()?;
        Ok(stat.processor)
    }
}

/// 调度策略
pub struct Policy;

impl Item for Policy {
    const ID: ItemId = ItemId::Policy;
    type Value = u32;

    fn extract(data: &ProcessData) -> Result<u32> {
        let stat = data.stat()?;
        Ok(stat.policy)
    }
}

/// Wchan（等待通道）
pub struct Wchan;

impl Item for Wchan {
    const ID: ItemId = ItemId::Wchan;
    type Value = String;

    fn extract(data: &ProcessData) -> Result<String> {
        use crate::Error;
        use std::fs;

        let path = format!("/proc/{}/wchan", data.pid);
        fs::read_to_string(&path)
            .map(|s| s.trim().to_string())
            .map_err(Error::Io)
    }
}

/// 可执行文件路径（/proc/\[pid\]/exe）
pub struct Exe;

impl Item for Exe {
    const ID: ItemId = ItemId::Exe;
    type Value = String;

    fn extract(data: &ProcessData) -> Result<String> {
        use crate::Error;
        use std::fs;

        let path = format!("/proc/{}/exe", data.pid);
        fs::read_link(&path).map_err(Error::Io).and_then(|p| {
            p.to_str()
                .map(String::from)
                .ok_or_else(|| Error::ParseError {
                    field: "exe".to_string(),
                    message: "Invalid UTF-8 in exe path".to_string(),
                })
        })
    }
}

/// 进程根目录（/proc/\[pid\]/root）
pub struct Root;

impl Item for Root {
    const ID: ItemId = ItemId::Root;
    type Value = String;

    fn extract(data: &ProcessData) -> Result<String> {
        use crate::Error;
        use std::fs;

        let path = format!("/proc/{}/root", data.pid);
        fs::read_link(&path).map_err(Error::Io).and_then(|p| {
            p.to_str()
                .map(String::from)
                .ok_or_else(|| Error::ParseError {
                    field: "root".to_string(),
                    message: "Invalid UTF-8 in root path".to_string(),
                })
        })
    }
}

/// 当前工作目录（/proc/\[pid\]/cwd）
pub struct Cwd;

impl Item for Cwd {
    const ID: ItemId = ItemId::Cwd;
    type Value = String;

    fn extract(data: &ProcessData) -> Result<String> {
        use crate::Error;
        use std::fs;

        let path = format!("/proc/{}/cwd", data.pid);
        fs::read_link(&path).map_err(Error::Io).and_then(|p| {
            p.to_str()
                .map(String::from)
                .ok_or_else(|| Error::ParseError {
                    field: "cwd".to_string(),
                    message: "Invalid UTF-8 in cwd path".to_string(),
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProcInfo;

    #[test]
    fn test_pid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let pid = process.get::<Pid>().unwrap();
        assert_eq!(pid, 1);
    }

    #[test]
    fn test_ppid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let ppid = process.get::<Ppid>().unwrap();
        // init/systemd 的父进程通常是 0
        assert_eq!(ppid, 0);
    }

    #[test]
    fn test_comm_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let comm = process.get::<Comm>().unwrap();
        // init/systemd 的命令名
        assert!(!comm.is_empty());
    }

    #[test]
    fn test_state_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let state = process.get::<State>().unwrap();
        // 状态应该是有效的字符
        assert!(matches!(
            state,
            'R' | 'S' | 'D' | 'Z' | 'T' | 'W' | 'X' | 'I'
        ));
    }

    #[test]
    fn test_num_threads_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let num_threads = process.get::<NumThreads>().unwrap();
        // 至少有一个线程
        assert!(num_threads >= 1);
    }

    #[test]
    fn test_exe_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        // PID 1 (init/systemd) 应该有可执行文件路径
        let exe = process.get::<Exe>();
        // 某些系统上可能因为权限问题无法读取，所以使用 is_ok() 或检查内容
        if let Ok(exe_path) = exe {
            assert!(!exe_path.is_empty());
            // 通常是 /sbin/init 或 /usr/lib/systemd/systemd
            assert!(exe_path.contains("init") || exe_path.contains("systemd"));
        }
    }

    #[test]
    fn test_root_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        // PID 1 的根目录通常是 /
        let root = process.get::<Root>();
        if let Ok(root_path) = root {
            assert!(!root_path.is_empty());
            // 通常应该是 /
            assert_eq!(root_path, "/");
        }
    }
}

/// 待处理信号掩码 (SigPnd)
pub struct SigPending;

impl Item for SigPending {
    const ID: ItemId = ItemId::SigPending;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let status = data.status()?;
        Ok(status.sig_pnd.unwrap_or(0))
    }
}

/// 阻塞信号掩码 (SigBlk)
pub struct SigBlocked;

impl Item for SigBlocked {
    const ID: ItemId = ItemId::SigBlocked;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let status = data.status()?;
        Ok(status.sig_blk.unwrap_or(0))
    }
}

/// 忽略信号掩码 (SigIgn)
pub struct SigIgnored;

impl Item for SigIgnored {
    const ID: ItemId = ItemId::SigIgnored;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let status = data.status()?;
        Ok(status.sig_ign.unwrap_or(0))
    }
}

/// 捕获信号掩码 (SigCgt)
pub struct SigCaught;

impl Item for SigCaught {
    const ID: ItemId = ItemId::SigCaught;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let status = data.status()?;
        Ok(status.sig_cgt.unwrap_or(0))
    }
}
