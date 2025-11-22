//! 进程选择器

use super::Process;

/// 进程选择器 trait
pub trait ProcessSelector: Send + Sync {
    fn should_select(&self, process: &Process) -> bool;
    fn name(&self) -> &str;
}

/// 选择所有进程
pub struct AllSelector;

impl ProcessSelector for AllSelector {
    fn should_select(&self, _process: &Process) -> bool {
        true
    }
    
    fn name(&self) -> &str {
        "all"
    }
}

/// 按 TTY 选择
pub struct TtySelector {
    pub tty_nr: i32,
    pub tty_name: Option<String>,
}

impl ProcessSelector for TtySelector {
    fn should_select(&self, process: &Process) -> bool {
        if self.tty_nr != 0 && process.tty_nr == self.tty_nr {
            return true;
        }
        if let (Some(ref expected), Some(ref actual)) = (&self.tty_name, &process.tty_name) {
            return expected == actual;
        }
        false
    }
    
    fn name(&self) -> &str {
        "tty"
    }
}

/// 按用户选择
pub struct UserSelector {
    pub uids: Vec<u32>,
    pub effective: bool,
}

impl ProcessSelector for UserSelector {
    fn should_select(&self, process: &Process) -> bool {
        let uid = if self.effective { process.euid } else { process.uid };
        self.uids.contains(&uid)
    }
    
    fn name(&self) -> &str {
        if self.effective { "euser" } else { "ruser" }
    }
}

/// 按 PID 选择
pub struct PidSelector {
    pub pids: Vec<i32>,
}

impl ProcessSelector for PidSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.pids.contains(&process.pid)
    }
    
    fn name(&self) -> &str {
        "pid"
    }
}