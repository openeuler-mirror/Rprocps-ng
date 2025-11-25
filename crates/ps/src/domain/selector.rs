//! 进程选择器
//!
//! 提供各种进程选择策略，用于根据不同条件筛选进程。

use super::Process;
use crate::config::{SelectionConfig, SelectionMode};

/// 进程选择器 trait
pub trait ProcessSelector: Send + Sync {
    /// 判断是否应该选择该进程
    fn should_select(&self, process: &Process) -> bool;
    
    /// 获取选择器名称
    fn name(&self) -> &str;
}

/// 从配置创建选择器
pub fn create_selector(config: &SelectionConfig) -> Box<dyn ProcessSelector> {
    match &config.mode {
        SelectionMode::All => Box::new(AllSelector),
        SelectionMode::AllWithTty => Box::new(AllWithTtySelector),
        SelectionMode::AllNoLeaders => Box::new(AllNoLeadersSelector),
        SelectionMode::CurrentTty => Box::new(CurrentTtySelector),
        SelectionMode::Quick(pids) => Box::new(PidSelector { pids: pids.clone() }),
        SelectionMode::Custom => Box::new(AllSelector), // 自定义模式需要额外处理
    }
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

/// 选择所有有 TTY 的进程
pub struct AllWithTtySelector;

impl ProcessSelector for AllWithTtySelector {
    fn should_select(&self, process: &Process) -> bool {
        process.has_tty()
    }
    
    fn name(&self) -> &str {
        "all_with_tty"
    }
}

/// 选择所有非会话领导者的进程
pub struct AllNoLeadersSelector;

impl ProcessSelector for AllNoLeadersSelector {
    fn should_select(&self, process: &Process) -> bool {
        !process.is_session_leader()
    }
    
    fn name(&self) -> &str {
        "all_no_leaders"
    }
}

/// 选择当前 TTY 的进程
pub struct CurrentTtySelector;

impl ProcessSelector for CurrentTtySelector {
    fn should_select(&self, process: &Process) -> bool {
        // TODO: 需要获取当前 TTY 并比较
        // 暂时返回 true，实际实现需要从环境获取当前 TTY
        process.has_tty()
    }
    
    fn name(&self) -> &str {
        "current_tty"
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

/// 按组选择
pub struct GroupSelector {
    pub gids: Vec<u32>,
    pub effective: bool,
}

impl ProcessSelector for GroupSelector {
    fn should_select(&self, process: &Process) -> bool {
        let gid = if self.effective { process.egid } else { process.gid };
        self.gids.contains(&gid)
    }
    
    fn name(&self) -> &str {
        if self.effective { "egroup" } else { "rgroup" }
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

/// 按 PPID 选择
pub struct PpidSelector {
    pub ppids: Vec<i32>,
}

impl ProcessSelector for PpidSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.ppids.contains(&process.ppid)
    }
    
    fn name(&self) -> &str {
        "ppid"
    }
}

/// 按会话 ID 选择
pub struct SessionSelector {
    pub sids: Vec<i32>,
}

impl ProcessSelector for SessionSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.sids.contains(&process.sid)
    }
    
    fn name(&self) -> &str {
        "sid"
    }
}

/// 按命令名选择
pub struct CommandSelector {
    pub commands: Vec<String>,
}

impl ProcessSelector for CommandSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.commands.iter().any(|cmd| process.comm.contains(cmd))
    }
    
    fn name(&self) -> &str {
        "command"
    }
}

/// 只选择运行中的进程
pub struct RunningSelector;

impl ProcessSelector for RunningSelector {
    fn should_select(&self, process: &Process) -> bool {
        process.is_running()
    }
    
    fn name(&self) -> &str {
        "running"
    }
}

/// 组合选择器（AND 逻辑）
pub struct AndSelector {
    pub selectors: Vec<Box<dyn ProcessSelector>>,
}

impl ProcessSelector for AndSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.selectors.iter().all(|s| s.should_select(process))
    }
    
    fn name(&self) -> &str {
        "and"
    }
}

/// 组合选择器（OR 逻辑）
pub struct OrSelector {
    pub selectors: Vec<Box<dyn ProcessSelector>>,
}

impl ProcessSelector for OrSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.selectors.iter().any(|s| s.should_select(process))
    }
    
    fn name(&self) -> &str {
        "or"
    }
}

/// 取反选择器
pub struct NotSelector {
    pub selector: Box<dyn ProcessSelector>,
}

impl ProcessSelector for NotSelector {
    fn should_select(&self, process: &Process) -> bool {
        !self.selector.should_select(process)
    }
    
    fn name(&self) -> &str {
        "not"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ProcessState;
    
    fn create_test_process(pid: i32, ppid: i32, has_tty: bool, is_leader: bool) -> Process {
        let mut p = Process::default();
        p.pid = pid;
        p.ppid = ppid;
        p.sid = if is_leader { pid } else { 1 };
        p.tty_nr = if has_tty { 1 } else { 0 };
        p.tty_name = if has_tty { Some("pts/0".to_string()) } else { None };
        p
    }
    
    #[test]
    fn test_all_selector() {
        let selector = AllSelector;
        let process = create_test_process(1, 0, false, true);
        assert!(selector.should_select(&process));
    }
    
    #[test]
    fn test_all_with_tty_selector() {
        let selector = AllWithTtySelector;
        
        let with_tty = create_test_process(1, 0, true, false);
        assert!(selector.should_select(&with_tty));
        
        let without_tty = create_test_process(2, 1, false, false);
        assert!(!selector.should_select(&without_tty));
    }
    
    #[test]
    fn test_all_no_leaders_selector() {
        let selector = AllNoLeadersSelector;
        
        let leader = create_test_process(1, 0, false, true);
        assert!(!selector.should_select(&leader));
        
        let non_leader = create_test_process(2, 1, false, false);
        assert!(selector.should_select(&non_leader));
    }
    
    #[test]
    fn test_pid_selector() {
        let selector = PidSelector {
            pids: vec![1, 2, 3],
        };
        
        let p1 = create_test_process(1, 0, false, false);
        assert!(selector.should_select(&p1));
        
        let p4 = create_test_process(4, 0, false, false);
        assert!(!selector.should_select(&p4));
    }
    
    #[test]
    fn test_ppid_selector() {
        let selector = PpidSelector {
            ppids: vec![1],
        };
        
        let child = create_test_process(10, 1, false, false);
        assert!(selector.should_select(&child));
        
        let other = create_test_process(20, 2, false, false);
        assert!(!selector.should_select(&other));
    }
    
    #[test]
    fn test_user_selector() {
        let selector = UserSelector {
            uids: vec![1000],
            effective: false,
        };
        
        let mut process = create_test_process(1, 0, false, false);
        process.uid = 1000;
        assert!(selector.should_select(&process));
        
        process.uid = 1001;
        assert!(!selector.should_select(&process));
    }
    
    #[test]
    fn test_running_selector() {
        let selector = RunningSelector;
        
        let mut running = create_test_process(1, 0, false, false);
        running.state = ProcessState::Running;
        assert!(selector.should_select(&running));
        
        let mut sleeping = create_test_process(2, 0, false, false);
        sleeping.state = ProcessState::Sleeping;
        assert!(!selector.should_select(&sleeping));
    }
    
    #[test]
    fn test_and_selector() {
        let selector = AndSelector {
            selectors: vec![
                Box::new(PidSelector { pids: vec![1, 2, 3] }),
                Box::new(AllWithTtySelector),
            ],
        };
        
        let p1_with_tty = create_test_process(1, 0, true, false);
        assert!(selector.should_select(&p1_with_tty));
        
        let p1_no_tty = create_test_process(1, 0, false, false);
        assert!(!selector.should_select(&p1_no_tty));
        
        let p4_with_tty = create_test_process(4, 0, true, false);
        assert!(!selector.should_select(&p4_with_tty));
    }
    
    #[test]
    fn test_or_selector() {
        let selector = OrSelector {
            selectors: vec![
                Box::new(PidSelector { pids: vec![1] }),
                Box::new(PidSelector { pids: vec![2] }),
            ],
        };
        
        let p1 = create_test_process(1, 0, false, false);
        assert!(selector.should_select(&p1));
        
        let p2 = create_test_process(2, 0, false, false);
        assert!(selector.should_select(&p2));
        
        let p3 = create_test_process(3, 0, false, false);
        assert!(!selector.should_select(&p3));
    }
    
    #[test]
    fn test_not_selector() {
        let selector = NotSelector {
            selector: Box::new(PidSelector { pids: vec![1] }),
        };
        
        let p1 = create_test_process(1, 0, false, false);
        assert!(!selector.should_select(&p1));
        
        let p2 = create_test_process(2, 0, false, false);
        assert!(selector.should_select(&p2));
    }
}