//! 进程数据采集
//!
//! 通过 libproc 采集进程信息，利用其类型安全的 Item 系统。

use libproc::{items::*, ProcInfo};

use crate::error::SkillError;
use crate::matcher::{ProcessInfo, ProcessMatcher};
use crate::types::MatchedProcess;

/// 进程采集器
///
/// 使用 libproc 的 ProcInfo 和 Process 类型访问进程信息，
/// 利用 Item 类型系统获取各种进程属性。
pub struct ProcessCollector;

impl ProcessCollector {
    /// 创建新的进程采集器
    pub fn new() -> Self {
        Self
    }

    /// 采集所有进程信息
    ///
    /// 使用 libproc 遍历所有进程，通过 Item 类型获取：
    /// - Pid: 进程 ID
    /// - Comm: 进程名
    /// - Euid/Ruid: 有效/真实用户 ID
    /// - TtyNr: 终端号
    ///
    /// # 返回
    ///
    /// 成功时返回进程信息列表，失败时返回错误。
    pub fn collect_all(&self) -> Result<Vec<ProcessInfo>, SkillError> {
        let proc_info = ProcInfo::new();
        let mut processes = Vec::new();

        // 获取当前进程的 PID，用于排除自身
        let self_pid = std::process::id() as i32;

        // 遍历所有进程
        if let Ok(iter) = proc_info.processes() {
            for process in iter {
                let pid = process.pid();

                // 排除自身进程
                if pid == self_pid {
                    continue;
                }

                // 尝试采集进程信息
                if let Some(info) = self.collect_process(&process) {
                    processes.push(info);
                }
            }
        }

        Ok(processes)
    }

    /// 查找匹配的进程
    ///
    /// 结合 ProcessMatcher 查找符合条件的进程。
    ///
    /// # 参数
    ///
    /// * `matcher` - 进程匹配器
    ///
    /// # 返回
    ///
    /// 成功时返回匹配的进程列表，失败时返回错误。
    pub fn find_matching(
        &self,
        matcher: &ProcessMatcher,
    ) -> Result<Vec<MatchedProcess>, SkillError> {
        let all_processes = self.collect_all()?;
        let mut matched = Vec::new();

        for process in all_processes {
            if matcher.matches(&process) {
                matched.push(MatchedProcess::new(
                    process.pid,
                    process.user.clone(),
                    process.tty.clone(),
                    process.command.clone(),
                ));
            }
        }

        Ok(matched)
    }

    /// 采集单个进程信息
    ///
    /// # 参数
    ///
    /// * `process` - libproc 进程句柄
    ///
    /// # 返回
    ///
    /// 成功时返回进程信息，失败时返回 None
    fn collect_process(&self, process: &libproc::Process) -> Option<ProcessInfo> {
        let pid = process.pid();

        // 获取进程名（comm）
        let command = process.get::<Comm>().ok()?;

        // 获取有效用户 ID 并转换为用户名
        let euid = process.get::<Euid>().unwrap_or(0);
        let user = uid_to_username(euid);

        // 获取终端号并转换为终端名称
        let tty_nr = process.get::<TtyNr>().unwrap_or(0);
        let tty = tty_nr_to_name(tty_nr);

        Some(ProcessInfo::new(pid, user, tty, command))
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// 将 UID 转换为用户名
///
/// # 参数
///
/// * `uid` - 用户 ID
///
/// # 返回
///
/// 用户名字符串。如果无法解析，返回 UID 的字符串表示。
pub fn uid_to_username(uid: u32) -> String {
    // 使用 libc 的 getpwuid 获取用户名
    unsafe {
        let passwd = libc::getpwuid(uid);
        if passwd.is_null() {
            return uid.to_string();
        }

        let name_ptr = (*passwd).pw_name;
        if name_ptr.is_null() {
            return uid.to_string();
        }

        std::ffi::CStr::from_ptr(name_ptr)
            .to_string_lossy()
            .into_owned()
    }
}

/// 将终端号转换为终端名称
///
/// # 参数
///
/// * `tty_nr` - 终端号
///
/// # 返回
///
/// 终端名称。如果终端号为 0 或无法识别，返回 None。
pub fn tty_nr_to_name(tty_nr: i32) -> Option<String> {
    if tty_nr == 0 {
        return None;
    }

    // 解析主设备号和次设备号
    let major = (tty_nr >> 8) & 0xff;
    let minor = tty_nr & 0xff;

    // 根据主设备号确定终端类型
    match major {
        4 => {
            // tty 设备
            if minor < 64 {
                Some(format!("tty{}", minor))
            } else {
                Some(format!("ttyS{}", minor - 64))
            }
        }
        136..=143 => {
            // pts 设备
            let pts_num = ((major - 136) << 8) | minor;
            Some(format!("pts/{}", pts_num))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== ProcessCollector 结构测试 ====================

    #[test]
    fn test_collector_new() {
        let _collector = ProcessCollector::new();
        // ProcessCollector 是零大小类型，无需断言
    }

    #[test]
    fn test_collector_default() {
        let _collector = ProcessCollector;
        // ProcessCollector 是零大小类型，无需断言
    }

    // ==================== collect_all 测试 ====================

    #[test]
    fn test_collect_all_returns_processes() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 应该至少有一些进程
        assert!(!processes.is_empty());
    }

    #[test]
    fn test_collect_all_contains_init() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 应该包含 PID 1 (init/systemd)
        let init = processes.iter().find(|p| p.pid == 1);
        assert!(init.is_some());

        let init = init.unwrap();
        assert!(!init.command.is_empty());
    }

    #[test]
    fn test_collect_all_excludes_self() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        let self_pid = std::process::id() as i32;
        let self_process = processes.iter().find(|p| p.pid == self_pid);
        assert!(self_process.is_none());
    }

    #[test]
    fn test_collected_process_has_valid_fields() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 检查第一个进程的字段
        if let Some(process) = processes.first() {
            assert!(process.pid > 0);
            assert!(!process.command.is_empty());
            assert!(!process.user.is_empty());
        }
    }

    // ==================== uid_to_username 测试 ====================

    #[test]
    fn test_uid_to_username_root() {
        let username = uid_to_username(0);
        assert_eq!(username, "root");
    }

    #[test]
    fn test_uid_to_username_unknown() {
        // 使用一个不太可能存在的 UID
        let username = uid_to_username(99999);
        // 如果用户不存在，应该返回 UID 字符串
        assert_eq!(username, "99999");
    }

    // ==================== tty_nr_to_name 测试 ====================

    #[test]
    fn test_tty_nr_to_name_zero() {
        assert_eq!(tty_nr_to_name(0), None);
    }

    #[test]
    fn test_tty_nr_to_name_tty() {
        // tty1 = major 4, minor 1 = (4 << 8) | 1 = 1025
        assert_eq!(tty_nr_to_name(1025), Some("tty1".to_string()));
    }

    #[test]
    fn test_tty_nr_to_name_pts() {
        // pts/0 = major 136, minor 0 = (136 << 8) | 0 = 34816
        assert_eq!(tty_nr_to_name(34816), Some("pts/0".to_string()));
        // pts/1 = major 136, minor 1 = (136 << 8) | 1 = 34817
        assert_eq!(tty_nr_to_name(34817), Some("pts/1".to_string()));
    }

    #[test]
    fn test_tty_nr_to_name_unknown() {
        // 未知的主设备号
        assert_eq!(tty_nr_to_name(256), None); // major 1, minor 0
    }

    // ==================== find_matching 测试 ====================

    #[test]
    fn test_find_matching_empty_criteria() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let criteria = SelectCriteria::new();
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 空条件不应该匹配任何进程
        assert!(matched.is_empty());
    }

    #[test]
    fn test_find_matching_by_user_root() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let mut criteria = SelectCriteria::new();
        criteria.users.push("root".to_string());
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 应该至少有一些 root 用户的进程
        assert!(!matched.is_empty());

        // 所有匹配的进程都应该属于 root
        for process in &matched {
            assert_eq!(process.user, "root");
        }
    }

    #[test]
    fn test_find_matching_by_command() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();

        // 先找一个存在的命令
        let all_processes = collector.collect_all().unwrap();
        if let Some(first) = all_processes.first() {
            let mut criteria = SelectCriteria::new();
            criteria.commands.push(first.command.clone());
            let matcher = ProcessMatcher::new(criteria);

            let matched = collector.find_matching(&matcher).unwrap();
            // 应该至少匹配一个进程
            assert!(!matched.is_empty());

            // 所有匹配的进程都应该有相同的命令
            for process in &matched {
                assert_eq!(process.command, first.command);
            }
        }
    }

    #[test]
    fn test_find_matching_by_tty() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();

        // 先找一个有终端的进程
        let all_processes = collector.collect_all().unwrap();
        let process_with_tty = all_processes.iter().find(|p| p.tty.is_some());

        if let Some(process) = process_with_tty {
            let tty = process.tty.as_ref().unwrap();
            let mut criteria = SelectCriteria::new();
            criteria.ttys.push(tty.clone());
            let matcher = ProcessMatcher::new(criteria);

            let matched = collector.find_matching(&matcher).unwrap();
            // 应该至少匹配一个进程
            assert!(!matched.is_empty());

            // 所有匹配的进程都应该有相同的终端
            for p in &matched {
                assert_eq!(p.tty.as_ref(), Some(tty));
            }
        }
    }

    #[test]
    fn test_find_matching_nonexistent_user() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let mut criteria = SelectCriteria::new();
        criteria.users.push("nonexistent_user_12345".to_string());
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 不存在的用户不应该匹配任何进程
        assert!(matched.is_empty());
    }

    #[test]
    fn test_find_matching_nonexistent_command() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let mut criteria = SelectCriteria::new();
        criteria
            .commands
            .push("nonexistent_command_12345".to_string());
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 不存在的命令不应该匹配任何进程
        assert!(matched.is_empty());
    }

    #[test]
    fn test_find_matching_by_pid() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();

        // 使用 PID 1 (init/systemd)
        let mut criteria = SelectCriteria::new();
        criteria.pids.push(1);
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 应该匹配 PID 1
        assert!(!matched.is_empty());
        assert!(matched.iter().any(|p| p.pid == 1));
    }

    #[test]
    fn test_find_matching_multiple_criteria_and_logic() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let mut criteria = SelectCriteria::new();
        // 添加多个不同类型的条件（AND 关系）
        criteria.users.push("root".to_string());
        criteria.pids.push(1);
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        // 应该只匹配 PID 1 且属于 root 用户的进程
        assert!(!matched.is_empty());
        // 验证所有匹配的进程都是 PID 1 且属于 root
        for process in &matched {
            assert_eq!(process.pid, 1);
            assert_eq!(process.user, "root");
        }
    }

    #[test]
    fn test_find_matching_multiple_same_type_or_logic() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        
        // 先找两个不同的进程
        let all_processes = collector.collect_all().unwrap();
        if all_processes.len() >= 2 {
            let pid1 = all_processes[0].pid;
            let pid2 = all_processes[1].pid;
            
            let mut criteria = SelectCriteria::new();
            // 添加多个相同类型的条件（OR 关系）
            criteria.pids.push(pid1);
            criteria.pids.push(pid2);
            let matcher = ProcessMatcher::new(criteria);

            let matched = collector.find_matching(&matcher).unwrap();
            // 应该匹配 pid1 或 pid2
            assert!(!matched.is_empty());
            assert!(matched.iter().any(|p| p.pid == pid1 || p.pid == pid2));
        }
    }

    // ==================== tty_nr_to_name 边界测试 ====================

    #[test]
    fn test_tty_nr_to_name_serial() {
        // ttyS0 = major 4, minor 64 = (4 << 8) | 64 = 1088
        assert_eq!(tty_nr_to_name(1088), Some("ttyS0".to_string()));
        // ttyS1 = major 4, minor 65 = (4 << 8) | 65 = 1089
        assert_eq!(tty_nr_to_name(1089), Some("ttyS1".to_string()));
    }

    #[test]
    fn test_tty_nr_to_name_pts_high() {
        // pts/256 = major 137, minor 0 = (137 << 8) | 0 = 35072
        assert_eq!(tty_nr_to_name(35072), Some("pts/256".to_string()));
    }

    // ==================== MatchedProcess 测试 ====================

    #[test]
    fn test_matched_process_fields() {
        use crate::types::SelectCriteria;

        let collector = ProcessCollector::new();
        let mut criteria = SelectCriteria::new();
        criteria.pids.push(1);
        let matcher = ProcessMatcher::new(criteria);

        let matched = collector.find_matching(&matcher).unwrap();
        if let Some(process) = matched.first() {
            // 验证 MatchedProcess 字段
            assert_eq!(process.pid, 1);
            assert!(!process.user.is_empty());
            assert!(!process.command.is_empty());
        }
    }
}
