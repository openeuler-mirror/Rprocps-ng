//! 进程匹配功能
//!
//! 定义进程匹配器，用于根据选择条件匹配进程。
//!
//! # 需求
//!
//! - 需求 1.1: 按用户选择进程
//! - 需求 2.1: 按终端选择进程
//! - 需求 3.1: 按命令选择进程

use crate::types::SelectCriteria;

/// 进程信息（用于匹配）
///
/// 包含匹配所需的进程属性。
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    /// 进程 ID
    pub pid: i32,
    /// 用户名
    pub user: String,
    /// 终端（如 "pts/0"）
    pub tty: Option<String>,
    /// 命令名
    pub command: String,
}

impl ProcessInfo {
    /// 创建新的进程信息
    pub fn new(pid: i32, user: String, tty: Option<String>, command: String) -> Self {
        Self {
            pid,
            user,
            tty,
            command,
        }
    }
}

/// 进程匹配器
///
/// 根据选择条件匹配进程。多个条件之间是 OR 关系，
/// 即进程只需满足任一条件即可被匹配。
///
/// # 需求
///
/// - 需求 1.1: 按用户选择进程
/// - 需求 2.1: 按终端选择进程
/// - 需求 3.1: 按命令选择进程
pub struct ProcessMatcher {
    /// 选择条件
    criteria: SelectCriteria,
}

impl ProcessMatcher {
    /// 创建新的进程匹配器
    pub fn new(criteria: SelectCriteria) -> Self {
        Self { criteria }
    }

    /// 检查进程是否匹配任一条件
    ///
    /// 多个条件之间是 OR 关系。如果没有任何条件，则不匹配任何进程。
    ///
    /// # 参数
    ///
    /// * `process` - 进程信息
    ///
    /// # 返回
    ///
    /// 如果进程匹配任一条件则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 按用户选择进程
    /// - 需求 2.1: 按终端选择进程
    /// - 需求 3.1: 按命令选择进程
    pub fn matches(&self, process: &ProcessInfo) -> bool {
        // 如果没有任何条件，不匹配任何进程
        if self.criteria.is_empty() {
            return false;
        }

        // 检查 PID 匹配
        if self.criteria.pids.contains(&process.pid) {
            return true;
        }

        // 检查用户匹配
        if self.matches_user(&process.user) {
            return true;
        }

        // 检查终端匹配
        if self.matches_tty(process.tty.as_deref()) {
            return true;
        }

        // 检查命令匹配
        if self.matches_command(&process.command) {
            return true;
        }

        false
    }

    /// 检查用户匹配
    ///
    /// # 参数
    ///
    /// * `user` - 用户名
    ///
    /// # 返回
    ///
    /// 如果用户名在选择条件中则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 按用户选择进程
    fn matches_user(&self, user: &str) -> bool {
        self.criteria.users.iter().any(|u| u == user)
    }

    /// 检查终端匹配
    ///
    /// 支持多种终端名称格式：
    /// - 完整路径：/dev/pts/0
    /// - 相对路径：pts/0
    /// - 简短名称：0（对于 pts）
    ///
    /// # 参数
    ///
    /// * `tty` - 终端名称
    ///
    /// # 返回
    ///
    /// 如果终端在选择条件中则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 2.1: 按终端选择进程
    fn matches_tty(&self, tty: Option<&str>) -> bool {
        let tty = match tty {
            Some(t) => t,
            None => return false,
        };

        for filter_tty in &self.criteria.ttys {
            // 精确匹配
            if tty == filter_tty {
                return true;
            }

            // 去除 /dev/ 前缀后匹配
            let tty_stripped = tty.strip_prefix("/dev/").unwrap_or(tty);
            let filter_stripped = filter_tty.strip_prefix("/dev/").unwrap_or(filter_tty);

            if tty_stripped == filter_stripped {
                return true;
            }

            // 支持简短名称匹配（如 "0" 匹配 "pts/0"）
            if tty_stripped.ends_with(&format!("/{}", filter_tty)) {
                return true;
            }

            // 支持 filter 是简短名称的情况
            if filter_stripped.ends_with(&format!(
                "/{}",
                tty_stripped.rsplit('/').next().unwrap_or("")
            )) {
                return true;
            }
        }

        false
    }

    /// 检查命令匹配
    ///
    /// # 参数
    ///
    /// * `command` - 命令名
    ///
    /// # 返回
    ///
    /// 如果命令名在选择条件中则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 3.1: 按命令选择进程
    fn matches_command(&self, command: &str) -> bool {
        self.criteria.commands.iter().any(|c| c == command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 创建测试用的进程信息
    fn make_process(pid: i32, user: &str, tty: Option<&str>, command: &str) -> ProcessInfo {
        ProcessInfo::new(
            pid,
            user.to_string(),
            tty.map(|t| t.to_string()),
            command.to_string(),
        )
    }

    /// 创建测试用的选择条件
    fn make_criteria() -> SelectCriteria {
        SelectCriteria::new()
    }

    // ==================== matches() 测试 ====================

    mod matches_tests {
        use super::*;

        #[test]
        fn test_empty_criteria_no_match() {
            let criteria = make_criteria();
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_pid_match() {
            let mut criteria = make_criteria();
            criteria.pids.push(1234);
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_pid_no_match() {
            let mut criteria = make_criteria();
            criteria.pids.push(5678);
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_or_logic_user_matches() {
            let mut criteria = make_criteria();
            criteria.users.push("root".to_string());
            criteria.commands.push("zsh".to_string()); // 不匹配
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 用户匹配，即使命令不匹配也应该返回 true
            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_or_logic_tty_matches() {
            let mut criteria = make_criteria();
            criteria.users.push("nobody".to_string()); // 不匹配
            criteria.ttys.push("pts/0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 终端匹配，即使用户不匹配也应该返回 true
            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_or_logic_command_matches() {
            let mut criteria = make_criteria();
            criteria.users.push("nobody".to_string()); // 不匹配
            criteria.ttys.push("pts/1".to_string()); // 不匹配
            criteria.commands.push("bash".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 命令匹配，即使用户和终端不匹配也应该返回 true
            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_all_conditions_no_match() {
            let mut criteria = make_criteria();
            criteria.users.push("nobody".to_string());
            criteria.ttys.push("pts/1".to_string());
            criteria.commands.push("zsh".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }
    }

    // ==================== matches_user() 测试 ====================

    mod matches_user_tests {
        use super::*;

        #[test]
        fn test_user_exact_match() {
            let mut criteria = make_criteria();
            criteria.users.push("root".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_user_no_match() {
            let mut criteria = make_criteria();
            criteria.users.push("nobody".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_user_multiple_users() {
            let mut criteria = make_criteria();
            criteria.users.push("nobody".to_string());
            criteria.users.push("root".to_string());
            criteria.users.push("daemon".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_user_case_sensitive() {
            let mut criteria = make_criteria();
            criteria.users.push("Root".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 用户名匹配应该区分大小写
            assert!(!matcher.matches(&process));
        }
    }

    // ==================== matches_tty() 测试 ====================

    mod matches_tty_tests {
        use super::*;

        #[test]
        fn test_tty_exact_match() {
            let mut criteria = make_criteria();
            criteria.ttys.push("pts/0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_tty_no_match() {
            let mut criteria = make_criteria();
            criteria.ttys.push("pts/1".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_tty_with_dev_prefix() {
            let mut criteria = make_criteria();
            criteria.ttys.push("/dev/pts/0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_tty_process_with_dev_prefix() {
            let mut criteria = make_criteria();
            criteria.ttys.push("pts/0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("/dev/pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_tty_short_name() {
            let mut criteria = make_criteria();
            criteria.ttys.push("0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_tty_none() {
            let mut criteria = make_criteria();
            criteria.ttys.push("pts/0".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", None, "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_tty_multiple() {
            let mut criteria = make_criteria();
            criteria.ttys.push("pts/1".to_string());
            criteria.ttys.push("pts/0".to_string());
            criteria.ttys.push("tty1".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_tty_console() {
            let mut criteria = make_criteria();
            criteria.ttys.push("tty1".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("tty1"), "bash");

            assert!(matcher.matches(&process));
        }
    }

    // ==================== matches_command() 测试 ====================

    mod matches_command_tests {
        use super::*;

        #[test]
        fn test_command_exact_match() {
            let mut criteria = make_criteria();
            criteria.commands.push("bash".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_command_no_match() {
            let mut criteria = make_criteria();
            criteria.commands.push("zsh".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_command_multiple() {
            let mut criteria = make_criteria();
            criteria.commands.push("zsh".to_string());
            criteria.commands.push("bash".to_string());
            criteria.commands.push("fish".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            assert!(matcher.matches(&process));
        }

        #[test]
        fn test_command_case_sensitive() {
            let mut criteria = make_criteria();
            criteria.commands.push("Bash".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 命令匹配应该区分大小写
            assert!(!matcher.matches(&process));
        }

        #[test]
        fn test_command_partial_no_match() {
            let mut criteria = make_criteria();
            criteria.commands.push("bas".to_string());
            let matcher = ProcessMatcher::new(criteria);
            let process = make_process(1234, "root", Some("pts/0"), "bash");

            // 部分匹配不应该成功
            assert!(!matcher.matches(&process));
        }
    }
}
