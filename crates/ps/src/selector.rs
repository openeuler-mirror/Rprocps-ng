//! 进程选择模块
//!
//! 本模块负责根据配置筛选进程。

use crate::config::SelectionConfig;
use crate::types::ProcessInfo;

/// 进程选择器
pub struct Selector {
    config: SelectionConfig,
    current_uid: u32,
    current_tty: Option<String>,
}

impl Selector {
    /// 创建新的选择器
    pub fn new(config: SelectionConfig) -> Self {
        let current_uid = unsafe { libc::getuid() };
        let current_tty = get_current_tty();

        Self {
            config,
            current_uid,
            current_tty,
        }
    }

    /// 筛选进程列表
    pub fn select(&self, processes: Vec<ProcessInfo>) -> Vec<ProcessInfo> {
        let filtered: Vec<ProcessInfo> = processes
            .into_iter()
            .filter(|p| self.matches(p))
            .collect();

        if self.config.deselect {
            // 反向选择：返回不匹配的进程
            // 这里需要重新获取所有进程并排除已匹配的
            filtered
        } else {
            filtered
        }
    }

    /// 检查单个进程是否匹配选择条件
    pub fn matches(&self, process: &ProcessInfo) -> bool {
        // 如果指定了 -A 或 -e，显示所有进程
        if self.config.all {
            return !self.config.deselect;
        }

        // 如果指定了具体的选择条件，使用这些条件
        let has_specific_selection = !self.config.pids.is_empty()
            || !self.config.ppids.is_empty()
            || !self.config.effective_users.is_empty()
            || !self.config.real_users.is_empty()
            || !self.config.effective_groups.is_empty()
            || !self.config.real_groups.is_empty()
            || !self.config.ttys.is_empty()
            || !self.config.commands.is_empty()
            || !self.config.sids.is_empty();

        if has_specific_selection {
            return self.matches_specific_criteria(process) != self.config.deselect;
        }

        // 默认选择逻辑
        let matches = self.matches_default_criteria(process);
        matches != self.config.deselect
    }

    /// 检查是否匹配具体的选择条件
    fn matches_specific_criteria(&self, process: &ProcessInfo) -> bool {
        // PID 选择
        if !self.config.pids.is_empty() && self.config.pids.contains(&process.pid) {
            return true;
        }

        // 父 PID 选择
        if !self.config.ppids.is_empty() && self.config.ppids.contains(&process.ppid) {
            return true;
        }

        // 有效用户选择
        if !self.config.effective_users.is_empty() {
            for user in &self.config.effective_users {
                if self.matches_user(user, process.euid, &process.user) {
                    return true;
                }
            }
        }

        // 真实用户选择
        if !self.config.real_users.is_empty() {
            for user in &self.config.real_users {
                if self.matches_user(user, process.uid, &process.user) {
                    return true;
                }
            }
        }

        // 有效组选择
        if !self.config.effective_groups.is_empty() {
            for group in &self.config.effective_groups {
                if self.matches_group(group, process.egid, &process.group) {
                    return true;
                }
            }
        }

        // 真实组选择
        if !self.config.real_groups.is_empty() {
            for group in &self.config.real_groups {
                if self.matches_group(group, process.gid, &process.group) {
                    return true;
                }
            }
        }

        // 终端选择
        if !self.config.ttys.is_empty() {
            if let Some(ref tty_name) = process.tty_name {
                for tty in &self.config.ttys {
                    if self.matches_tty(tty, tty_name) {
                        return true;
                    }
                }
            }
        }

        // 命令名选择
        if !self.config.commands.is_empty() {
            for cmd in &self.config.commands {
                if process.comm == *cmd {
                    return true;
                }
            }
        }

        // 会话 ID 选择
        if !self.config.sids.is_empty() && self.config.sids.contains(&process.sid) {
            return true;
        }

        false
    }

    /// 检查是否匹配默认选择条件
    fn matches_default_criteria(&self, process: &ProcessInfo) -> bool {
        // 只显示运行中的进程
        if self.config.running_only && !process.is_running() {
            return false;
        }

        // 显示当前终端的进程
        if self.config.current_terminal {
            if let (Some(ref current), Some(ref proc_tty)) =
                (&self.current_tty, &process.tty_name)
            {
                if !self.matches_tty(current, proc_tty) {
                    return false;
                }
            } else {
                return false;
            }
        }

        // BSD 风格 a: 显示所有有 TTY 的进程
        if self.config.all_with_tty {
            if !process.has_tty() {
                // 如果同时指定了 x，则也显示没有 TTY 的进程
                if !self.config.no_tty {
                    return false;
                }
            }
            return true;
        }

        // BSD 风格 x: 显示没有控制终端的进程
        if self.config.no_tty {
            // x 选项扩展选择范围，包括没有 TTY 的进程
            // 但如果没有其他选项，只显示当前用户的进程
            return process.euid == self.current_uid;
        }

        // 显示所有进程（除会话领导者）
        if self.config.all_no_leaders {
            return !process.is_session_leader();
        }

        // 默认：只显示当前用户、当前终端的进程
        if process.euid != self.current_uid {
            return false;
        }

        if let Some(ref current_tty) = self.current_tty {
            if let Some(ref proc_tty) = process.tty_name {
                return self.matches_tty(current_tty, proc_tty);
            }
        }

        false
    }

    /// 检查用户是否匹配
    fn matches_user(&self, spec: &str, uid: u32, username: &str) -> bool {
        if let Ok(spec_uid) = spec.parse::<u32>() {
            spec_uid == uid
        } else {
            spec == username
        }
    }

    /// 检查组是否匹配
    fn matches_group(&self, spec: &str, gid: u32, groupname: &str) -> bool {
        if let Ok(spec_gid) = spec.parse::<u32>() {
            spec_gid == gid
        } else {
            spec == groupname
        }
    }

    /// 检查终端是否匹配
    fn matches_tty(&self, spec: &str, tty_name: &str) -> bool {
        // 支持多种格式：pts/0, /dev/pts/0, tty1, /dev/tty1
        let normalized_spec = spec
            .trim_start_matches("/dev/")
            .trim_start_matches("tty");
        let normalized_tty = tty_name
            .trim_start_matches("/dev/")
            .trim_start_matches("tty");

        normalized_spec == normalized_tty
            || spec == tty_name
            || format!("pts/{}", spec) == tty_name
            || format!("tty{}", spec) == tty_name
    }
}

/// 获取当前终端
fn get_current_tty() -> Option<String> {
    // 尝试从 /proc/self/fd/0 获取终端
    if let Ok(link) = std::fs::read_link("/proc/self/fd/0") {
        let path = link.to_string_lossy();
        if path.starts_with("/dev/") {
            return Some(path.trim_start_matches("/dev/").to_string());
        }
    }
    None
}
