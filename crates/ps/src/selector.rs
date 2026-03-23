//! 进程选择模块
//!
//! 本模块负责根据配置筛选进程。
//!
//! # 选择逻辑
//!
//! 进程选择遵循以下规则：
//! - 同类条件使用 OR 逻辑组合（如多个 PID、多个用户）
//! - 不同类条件使用 AND 逻辑组合（如 PID 和用户同时指定）
//! - `-N` 或 `--deselect` 选项反转最终选择结果

use crate::config::SelectionConfig;
use crate::types::ProcessInfo;

/// 进程选择器
///
/// 根据配置筛选进程列表。支持多种选择条件：
/// - 按 PID、父 PID 选择
/// - 按用户（有效/真实）选择
/// - 按组（有效/真实）选择
/// - 按终端选择
/// - 按命令名选择
/// - 按会话 ID 选择
/// - 按进程状态选择
pub struct Selector {
    config: SelectionConfig,
    current_uid: u32,
    current_tty: Option<String>,
}

impl Selector {
    /// 创建新的选择器
    ///
    /// # 参数
    /// - `config`: 选择配置
    ///
    /// # 返回
    /// 新的选择器实例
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
    ///
    /// # 参数
    /// - `processes`: 待筛选的进程列表
    ///
    /// # 返回
    /// 符合选择条件的进程列表
    pub fn select(&self, processes: Vec<ProcessInfo>) -> Vec<ProcessInfo> {
        processes.into_iter().filter(|p| self.matches(p)).collect()
    }

    /// 检查单个进程是否匹配选择条件
    ///
    /// # 参数
    /// - `process`: 待检查的进程
    ///
    /// # 返回
    /// 如果进程匹配选择条件则返回 `true`
    pub fn matches(&self, process: &ProcessInfo) -> bool {
        let base_match = self.matches_internal(process);

        // 如果指定了 deselect，反转结果
        if self.config.deselect {
            !base_match
        } else {
            base_match
        }
    }

    /// 内部匹配逻辑（不考虑 deselect）
    fn matches_internal(&self, process: &ProcessInfo) -> bool {
        if self.config.running_only && !process.is_running() {
            return false;
        }

        if self.config.all {
            return true;
        }

        if self.config.all_no_leaders {
            return !process.is_session_leader();
        }

        // -S/--cumulative: 显示当前用户所有有 TTY 的进程
        if self.config.cumulative {
            return process.has_tty() && process.euid == self.current_uid;
        }

        // 检查是否有具体的列表选择条件
        let has_list_selection = self.has_list_selection();

        if has_list_selection {
            return self.matches_list_criteria(process);
        }

        // 没有列表选择条件时，使用默认/简单选择逻辑
        self.matches_simple_criteria(process)
    }

    /// 检查是否有列表选择条件
    fn has_list_selection(&self) -> bool {
        !self.config.pids.is_empty()
            || !self.config.ppids.is_empty()
            || !self.config.effective_users.is_empty()
            || !self.config.real_users.is_empty()
            || !self.config.effective_groups.is_empty()
            || !self.config.real_groups.is_empty()
            || !self.config.ttys.is_empty()
            || !self.config.commands.is_empty()
            || !self.config.sids.is_empty()
            || !self.config.containers.is_empty()
            || !self.config.pods.is_empty()
            || !self.config.namespaces.is_empty()
    }

    /// 检查是否匹配列表选择条件
    ///
    /// 同类条件使用 OR 逻辑，不同类条件使用 AND 逻辑
    fn matches_list_criteria(&self, process: &ProcessInfo) -> bool {
        if !self.config.pids.is_empty() && !self.config.pids.contains(&process.pid) {
            return false;
        }

        if !self.config.ppids.is_empty() && !self.config.ppids.contains(&process.ppid) {
            return false;
        }

        if !self.config.effective_users.is_empty()
            && !self.matches_any_user(&self.config.effective_users, process.euid, &process.user)
        {
            return false;
        }

        if !self.config.real_users.is_empty()
            && !self.matches_any_user(&self.config.real_users, process.uid, process.real_user())
        {
            return false;
        }

        if !self.config.effective_groups.is_empty()
            && !self.matches_any_group(&self.config.effective_groups, process.egid, &process.group)
        {
            return false;
        }

        if !self.config.real_groups.is_empty()
            && !self.matches_any_group(&self.config.real_groups, process.gid, process.real_group())
        {
            return false;
        }

        if !self.config.ttys.is_empty() && !self.matches_any_tty(&self.config.ttys, process) {
            return false;
        }

        if !self.config.commands.is_empty() && !self.config.commands.contains(&process.comm) {
            return false;
        }

        if !self.config.sids.is_empty() && !self.config.sids.contains(&process.sid) {
            return false;
        }

        // 容器过滤
        if !self.config.containers.is_empty() {
            match &process.container_id {
                Some(ctid) => {
                    if !self.config.containers.iter().any(|c| {
                        // 支持完整 ID 或短格式 ID 匹配
                        ctid.starts_with(c) || c.starts_with(ctid)
                    }) {
                        return false;
                    }
                }
                None => return false,
            }
        }

        if !self.config.pods.is_empty() {
            match &process.pod_name {
                Some(pod) => {
                    if !self.config.pods.contains(pod) {
                        return false;
                    }
                }
                None => return false,
            }
        }

        if !self.config.namespaces.is_empty() {
            match &process.namespace {
                Some(ns) => {
                    if !self.config.namespaces.contains(ns) {
                        return false;
                    }
                }
                None => return false,
            }
        }

        true
    }

    /// 检查是否匹配简单选择条件（无列表选择时使用）
    fn matches_simple_criteria(&self, process: &ProcessInfo) -> bool {
        // BSD 默认选择：显示当前用户的所有有 TTY 的进程
        if self.config.bsd_default {
            return process.euid == self.current_uid && process.has_tty();
        }

        // 显示当前终端的进程 (T 选项)
        if self.config.current_terminal {
            return self.matches_current_terminal(process);
        }

        if self.config.unix_all_with_tty {
            return process.has_tty() && !process.is_session_leader();
        }

        if self.config.all_with_tty || self.config.no_tty {
            return self.matches_bsd_ax_criteria(process);
        }

        // 默认选择：只显示当前用户、当前终端的进程
        self.matches_default_criteria(process)
    }

    /// 检查是否匹配当前终端
    fn matches_current_terminal(&self, process: &ProcessInfo) -> bool {
        match (&self.current_tty, &process.tty_name) {
            (Some(current), Some(proc_tty)) => self.matches_tty(current, proc_tty),
            _ => false,
        }
    }

    /// 检查是否匹配 BSD a/x 条件
    ///
    /// BSD 风格选择逻辑：
    /// - `a` 单独使用：显示所有有 TTY 的进程
    /// - `x` 单独使用：显示当前用户的所有进程（包括无 TTY 的）
    /// - `ax` 组合使用：显示所有进程（有 TTY 或无 TTY）
    fn matches_bsd_ax_criteria(&self, process: &ProcessInfo) -> bool {
        let has_tty = process.has_tty();

        match (self.config.all_with_tty, self.config.no_tty) {
            // ax 组合：显示所有进程
            (true, true) => true,
            // 只有 a：显示所有有 TTY 的进程
            (true, false) => has_tty,
            // 只有 x：显示当前用户的所有进程（包括无 TTY 的）
            (false, true) => process.euid == self.current_uid,
            // 不应该到达这里
            (false, false) => false,
        }
    }

    /// 检查是否匹配默认选择条件
    ///
    /// 默认情况下，显示当前用户且与当前终端关联的进程
    fn matches_default_criteria(&self, process: &ProcessInfo) -> bool {
        // 必须是当前用户的进程
        if process.euid != self.current_uid {
            return false;
        }

        // 必须与当前终端关联
        self.matches_current_terminal(process)
    }

    /// 检查是否匹配任一用户
    fn matches_any_user(&self, specs: &[String], uid: u32, username: &str) -> bool {
        specs
            .iter()
            .any(|spec| self.matches_user(spec, uid, username))
    }

    /// 检查是否匹配任一组
    fn matches_any_group(&self, specs: &[String], gid: u32, groupname: &str) -> bool {
        specs
            .iter()
            .any(|spec| self.matches_group(spec, gid, groupname))
    }

    /// 检查是否匹配任一终端
    fn matches_any_tty(&self, specs: &[String], process: &ProcessInfo) -> bool {
        match &process.tty_name {
            Some(tty_name) => specs.iter().any(|spec| self.matches_tty(spec, tty_name)),
            None => false,
        }
    }

    /// 检查用户是否匹配
    ///
    /// 支持用户名或 UID 匹配
    fn matches_user(&self, spec: &str, uid: u32, username: &str) -> bool {
        if let Ok(spec_uid) = spec.parse::<u32>() {
            spec_uid == uid
        } else {
            spec == username
        }
    }

    /// 检查组是否匹配
    ///
    /// 支持组名或 GID 匹配
    fn matches_group(&self, spec: &str, gid: u32, groupname: &str) -> bool {
        if let Ok(spec_gid) = spec.parse::<u32>() {
            spec_gid == gid
        } else {
            spec == groupname
        }
    }

    /// 检查终端是否匹配
    ///
    /// 支持多种格式：
    /// - `pts/0`
    /// - `/dev/pts/0`
    /// - `tty1`
    /// - `/dev/tty1`
    /// - `0` (匹配 pts/0)
    /// - `1` (匹配 tty1)
    fn matches_tty(&self, spec: &str, tty_name: &str) -> bool {
        // 直接匹配
        if spec == tty_name {
            return true;
        }

        // 规范化后匹配
        let normalized_spec = normalize_tty(spec);
        let normalized_tty = normalize_tty(tty_name);

        if normalized_spec == normalized_tty {
            return true;
        }

        // 尝试数字匹配（如 "0" 匹配 "pts/0"）
        if spec.parse::<u32>().is_ok()
            && (tty_name == format!("pts/{}", spec) || tty_name == format!("tty{}", spec))
        {
            return true;
        }

        // 尝试 pts/N 格式匹配
        if spec.starts_with("pts/") || spec.starts_with("tty") {
            return spec == tty_name;
        }

        false
    }
}

/// 规范化终端名称
fn normalize_tty(tty: &str) -> &str {
    tty.trim_start_matches("/dev/")
}

/// 获取当前终端
fn get_current_tty() -> Option<String> {
    // 首先尝试从 /proc/self/stat 获取 tty_nr
    if let Some(tty) = get_tty_from_stat() {
        return Some(tty);
    }

    // 尝试从 /proc/self/fd/0 获取终端
    if let Ok(link) = std::fs::read_link("/proc/self/fd/0") {
        let path = link.to_string_lossy();
        if path.starts_with("/dev/") {
            return Some(path.trim_start_matches("/dev/").to_string());
        }
    }

    // 尝试从 /proc/self/fd/1 获取终端
    if let Ok(link) = std::fs::read_link("/proc/self/fd/1") {
        let path = link.to_string_lossy();
        if path.starts_with("/dev/") {
            return Some(path.trim_start_matches("/dev/").to_string());
        }
    }

    // 尝试从 /proc/self/fd/2 获取终端
    if let Ok(link) = std::fs::read_link("/proc/self/fd/2") {
        let path = link.to_string_lossy();
        if path.starts_with("/dev/") {
            return Some(path.trim_start_matches("/dev/").to_string());
        }
    }

    None
}

/// 从 /proc/self/stat 获取 tty_nr 并转换为终端名称
fn get_tty_from_stat() -> Option<String> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;

    // 找到 comm 字段的结束位置（第一个 ')' 后面）
    let comm_end = stat.rfind(')')?;
    let fields: Vec<&str> = stat[comm_end + 2..].split_whitespace().collect();

    // tty_nr 是第 5 个字段（从 comm 后面开始计数，索引为 4）
    // 格式：state ppid pgrp session tty_nr ...
    let tty_nr: u32 = fields.get(4)?.parse().ok()?;

    if tty_nr == 0 {
        return None;
    }

    // 解析设备号
    let major = (tty_nr >> 8) & 0xfff;
    let minor = (tty_nr & 0xff) | ((tty_nr >> 12) & 0xfff00);

    // 根据主设备号确定终端类型
    match major {
        136..=143 => {
            // pts 设备，主设备号 136-143
            Some(format!("pts/{}", minor))
        }
        4 => {
            // tty 设备
            if minor < 64 {
                Some(format!("tty{}", minor))
            } else {
                Some(format!("ttyS{}", minor - 64))
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_process(pid: i32, uid: u32, tty: Option<&str>) -> ProcessInfo {
        ProcessInfo {
            pid,
            ppid: 1,
            pgid: pid,
            sid: pid,
            uid,
            euid: uid,
            gid: 1000,
            egid: 1000,
            user: "testuser".to_string(),
            group: "testgroup".to_string(),
            tty_name: tty.map(|s| s.to_string()),
            comm: "test".to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn test_select_all() {
        let config = SelectionConfig {
            all: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process = create_test_process(1234, 1000, Some("pts/0"));
        assert!(selector.matches(&process));
    }

    #[test]
    fn test_select_by_pid() {
        let config = SelectionConfig {
            pids: vec![1234],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process1 = create_test_process(1234, 1000, Some("pts/0"));
        let process2 = create_test_process(5678, 1000, Some("pts/0"));

        assert!(selector.matches(&process1));
        assert!(!selector.matches(&process2));
    }

    #[test]
    fn test_select_by_ppid() {
        let config = SelectionConfig {
            ppids: vec![1],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process = create_test_process(1234, 1000, Some("pts/0"));
        assert!(selector.matches(&process));
    }

    #[test]
    fn test_deselect() {
        let config = SelectionConfig {
            all: true,
            deselect: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process = create_test_process(1234, 1000, Some("pts/0"));
        // deselect 反转结果，all=true 变成 false
        assert!(!selector.matches(&process));
    }

    #[test]
    fn test_matches_tty() {
        let config = SelectionConfig::default();
        let selector = Selector::new(config);

        // 直接匹配
        assert!(selector.matches_tty("pts/0", "pts/0"));

        // 带 /dev/ 前缀
        assert!(selector.matches_tty("/dev/pts/0", "pts/0"));
        assert!(selector.matches_tty("pts/0", "/dev/pts/0"));

        // 数字匹配
        assert!(selector.matches_tty("0", "pts/0"));
        assert!(selector.matches_tty("1", "tty1"));
    }

    #[test]
    fn test_matches_user() {
        let config = SelectionConfig::default();
        let selector = Selector::new(config);

        // 用户名匹配
        assert!(selector.matches_user("testuser", 1000, "testuser"));
        assert!(!selector.matches_user("otheruser", 1000, "testuser"));

        // UID 匹配
        assert!(selector.matches_user("1000", 1000, "testuser"));
        assert!(!selector.matches_user("2000", 1000, "testuser"));
    }

    #[test]
    fn test_all_no_leaders() {
        let config = SelectionConfig {
            all_no_leaders: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        // 会话领导者（pid == sid）
        let leader = ProcessInfo {
            pid: 1234,
            sid: 1234,
            ..Default::default()
        };
        assert!(!selector.matches(&leader));

        // 非会话领导者
        let non_leader = ProcessInfo {
            pid: 1234,
            sid: 1000,
            ..Default::default()
        };
        assert!(selector.matches(&non_leader));
    }

    #[test]
    fn test_unix_all_with_tty() {
        let config = SelectionConfig {
            unix_all_with_tty: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        // 有 TTY 且非会话领导者 - 应该匹配
        let process1 = ProcessInfo {
            pid: 1234,
            sid: 1000,
            tty_nr: 1,
            tty_name: Some("pts/0".to_string()),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        // 有 TTY 但是会话领导者 - 不应该匹配
        let process2 = ProcessInfo {
            pid: 1234,
            sid: 1234,
            tty_nr: 1,
            tty_name: Some("pts/0".to_string()),
            ..Default::default()
        };
        assert!(!selector.matches(&process2));

        // 无 TTY - 不应该匹配
        let process3 = ProcessInfo {
            pid: 1234,
            sid: 1000,
            tty_nr: 0,
            tty_name: None,
            ..Default::default()
        };
        assert!(!selector.matches(&process3));
    }

    #[test]
    fn test_bsd_all_with_tty() {
        let config = SelectionConfig {
            all_with_tty: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        // 有 TTY - 应该匹配（即使是会话领导者）
        let process1 = ProcessInfo {
            pid: 1234,
            sid: 1234,
            tty_nr: 1,
            tty_name: Some("pts/0".to_string()),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        // 无 TTY - 不应该匹配
        let process2 = ProcessInfo {
            pid: 1234,
            sid: 1000,
            tty_nr: 0,
            tty_name: None,
            ..Default::default()
        };
        assert!(!selector.matches(&process2));
    }

    #[test]
    fn test_bsd_ax_combination() {
        let config = SelectionConfig {
            all_with_tty: true,
            no_tty: true,
            ..Default::default()
        };
        let selector = Selector::new(config);

        // 有 TTY - 应该匹配
        let process1 = ProcessInfo {
            pid: 1234,
            tty_nr: 1,
            tty_name: Some("pts/0".to_string()),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        // 无 TTY - 也应该匹配
        let process2 = ProcessInfo {
            pid: 1234,
            tty_nr: 0,
            tty_name: None,
            ..Default::default()
        };
        assert!(selector.matches(&process2));
    }

    #[test]
    fn test_running_only() {
        let config = SelectionConfig {
            running_only: true,
            all: true, // 需要配合其他选项使用
            ..Default::default()
        };
        let selector = Selector::new(config);

        // 运行中的进程 - 应该匹配
        let running = ProcessInfo {
            pid: 1234,
            state: crate::types::ProcessState::Running,
            ..Default::default()
        };
        assert!(selector.matches(&running));

        // 睡眠中的进程 - 不应该匹配
        let sleeping = ProcessInfo {
            pid: 1234,
            state: crate::types::ProcessState::Sleeping,
            ..Default::default()
        };
        assert!(!selector.matches(&sleeping));
    }

    #[test]
    fn test_select_by_effective_user() {
        let config = SelectionConfig {
            effective_users: vec!["testuser".to_string()],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process1 = ProcessInfo {
            pid: 1234,
            euid: 1000,
            user: "testuser".to_string(),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        let process2 = ProcessInfo {
            pid: 1234,
            euid: 2000,
            user: "otheruser".to_string(),
            ..Default::default()
        };
        assert!(!selector.matches(&process2));
    }

    #[test]
    fn test_select_by_command() {
        let config = SelectionConfig {
            commands: vec!["bash".to_string()],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process1 = ProcessInfo {
            pid: 1234,
            comm: "bash".to_string(),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        let process2 = ProcessInfo {
            pid: 1234,
            comm: "zsh".to_string(),
            ..Default::default()
        };
        assert!(!selector.matches(&process2));
    }

    #[test]
    fn test_select_by_session() {
        let config = SelectionConfig {
            sids: vec![1000],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process1 = ProcessInfo {
            pid: 1234,
            sid: 1000,
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        let process2 = ProcessInfo {
            pid: 1234,
            sid: 2000,
            ..Default::default()
        };
        assert!(!selector.matches(&process2));
    }

    #[test]
    fn test_multiple_criteria_and_logic() {
        let config = SelectionConfig {
            pids: vec![1234],
            effective_users: vec!["testuser".to_string()],
            ..Default::default()
        };
        let selector = Selector::new(config);

        // PID 匹配且用户匹配 - 应该匹配
        let process1 = ProcessInfo {
            pid: 1234,
            euid: 1000,
            user: "testuser".to_string(),
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        // PID 匹配但用户不匹配 - 不应该匹配
        let process2 = ProcessInfo {
            pid: 1234,
            euid: 2000,
            user: "otheruser".to_string(),
            ..Default::default()
        };
        assert!(!selector.matches(&process2));

        // 用户匹配但 PID 不匹配 - 不应该匹配
        let process3 = ProcessInfo {
            pid: 5678,
            euid: 1000,
            user: "testuser".to_string(),
            ..Default::default()
        };
        assert!(!selector.matches(&process3));
    }

    #[test]
    fn test_multiple_pids_or_logic() {
        let config = SelectionConfig {
            pids: vec![1234, 5678],
            ..Default::default()
        };
        let selector = Selector::new(config);

        let process1 = ProcessInfo {
            pid: 1234,
            ..Default::default()
        };
        assert!(selector.matches(&process1));

        let process2 = ProcessInfo {
            pid: 5678,
            ..Default::default()
        };
        assert!(selector.matches(&process2));

        let process3 = ProcessInfo {
            pid: 9999,
            ..Default::default()
        };
        assert!(!selector.matches(&process3));
    }
}
