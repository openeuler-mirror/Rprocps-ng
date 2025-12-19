//! 核心类型定义
//!
//! 定义 pgrep 使用的核心数据类型。

/// 匹配模式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum MatchMode {
    /// 匹配进程名
    #[default]
    ProcessName,
    /// 匹配完整命令行
    FullCommand,
}

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum OutputFormat {
    /// 仅 PID
    #[default]
    PidOnly,
    /// PID 和进程名
    PidAndName,
    /// PID 和完整命令行
    PidAndCommand,
    /// 计数
    Count,
}

/// 选择模式
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SelectMode {
    /// 所有匹配
    #[default]
    All,
    /// 最新进程
    Newest,
    /// 最旧进程
    Oldest,
}

/// 进程过滤条件
#[derive(Clone, Debug, Default)]
pub struct ProcessFilter {
    /// 有效用户
    pub euids: Vec<u32>,
    /// 真实用户
    pub uids: Vec<u32>,
    /// 真实组 ID
    pub gids: Vec<u32>,
    /// 进程组
    pub pgroups: Vec<i32>,
    /// 终端
    pub ttys: Vec<String>,
    /// 父进程
    pub ppids: Vec<i32>,
    /// 会话
    pub sids: Vec<i32>,
    /// 启动时间阈值（秒）- 仅返回启动超过指定秒数的进程
    pub older_than: Option<u64>,
    /// 运行状态过滤（需求 4.8）
    /// 有效状态：D（不可中断睡眠）、I（空闲）、R（运行）、S（可中断睡眠）、
    /// T（停止）、t（跟踪停止）、W（分页）、X（死亡）、Z（僵尸）
    pub runstates: Vec<char>,
    /// 是否排除祖先进程（需求 4.9）
    pub ignore_ancestors: bool,
}

/// PID 文件选项（需求 5.1, 5.2）
#[derive(Clone, Debug, Default)]
pub struct PidFileOptions {
    /// PID 文件路径
    pub pidfile: Option<String>,
    /// 是否检查锁定
    pub check_lock: bool,
}

/// 命名空间过滤条件（需求 6.1, 6.2, 6.3）
///
/// 用于按命名空间和 cgroup 过滤进程。
#[derive(Clone, Debug, Default)]
pub struct NamespaceFilter {
    /// 目标进程 PID（用于命名空间比较）
    pub ns_pid: Option<i32>,
    /// 要比较的命名空间类型列表
    /// 有效值：ipc, mnt, net, pid, user, uts
    pub ns_list: Vec<String>,
    /// cgroup v2 名称列表
    pub cgroups: Vec<String>,
}

/// 有效的命名空间类型
pub const VALID_NAMESPACES: &[&str] = &["ipc", "mnt", "net", "pid", "user", "uts"];

/// 默认的命名空间类型列表（当 --nslist 未指定时使用）
pub const DEFAULT_NAMESPACES: &[&str] = &["ipc", "mnt", "net", "pid", "user", "uts"];

/// 匹配结果
#[derive(Clone, Debug)]
pub struct MatchResult {
    /// 进程 ID
    pub pid: i32,
    /// 进程名
    pub name: String,
    /// 完整命令行
    pub cmdline: String,
    /// 启动时间
    pub start_time: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    // 测试 MatchMode 枚举变体
    #[test]
    fn test_match_mode_variants() {
        let process_name = MatchMode::ProcessName;
        let full_command = MatchMode::FullCommand;

        assert_eq!(process_name, MatchMode::ProcessName);
        assert_eq!(full_command, MatchMode::FullCommand);
        assert_ne!(process_name, full_command);
    }

    #[test]
    fn test_match_mode_default() {
        let default_mode = MatchMode::default();
        assert_eq!(default_mode, MatchMode::ProcessName);
    }

    #[test]
    fn test_match_mode_clone() {
        let mode = MatchMode::FullCommand;
        let cloned = mode;
        assert_eq!(mode, cloned);
    }

    // 测试 OutputFormat 枚举变体
    #[test]
    fn test_output_format_variants() {
        let pid_only = OutputFormat::PidOnly;
        let pid_and_name = OutputFormat::PidAndName;
        let pid_and_command = OutputFormat::PidAndCommand;
        let count = OutputFormat::Count;

        assert_eq!(pid_only, OutputFormat::PidOnly);
        assert_eq!(pid_and_name, OutputFormat::PidAndName);
        assert_eq!(pid_and_command, OutputFormat::PidAndCommand);
        assert_eq!(count, OutputFormat::Count);
    }

    #[test]
    fn test_output_format_default() {
        let default_format = OutputFormat::default();
        assert_eq!(default_format, OutputFormat::PidOnly);
    }

    // 测试 SelectMode 枚举变体
    #[test]
    fn test_select_mode_variants() {
        let all = SelectMode::All;
        let newest = SelectMode::Newest;
        let oldest = SelectMode::Oldest;

        assert_eq!(all, SelectMode::All);
        assert_eq!(newest, SelectMode::Newest);
        assert_eq!(oldest, SelectMode::Oldest);
    }

    #[test]
    fn test_select_mode_default() {
        let default_mode = SelectMode::default();
        assert_eq!(default_mode, SelectMode::All);
    }

    // 测试 ProcessFilter 结构
    #[test]
    fn test_process_filter_default() {
        let filter = ProcessFilter::default();

        assert!(filter.euids.is_empty());
        assert!(filter.uids.is_empty());
        assert!(filter.gids.is_empty());
        assert!(filter.pgroups.is_empty());
        assert!(filter.ttys.is_empty());
        assert!(filter.ppids.is_empty());
        assert!(filter.sids.is_empty());
        assert!(filter.older_than.is_none());
        assert!(filter.runstates.is_empty());
        assert!(!filter.ignore_ancestors);
    }

    #[test]
    fn test_process_filter_with_values() {
        let filter = ProcessFilter {
            euids: vec![1000, 1001],
            uids: vec![0],
            gids: vec![100, 200],
            pgroups: vec![100],
            ttys: vec!["pts/0".to_string(), "tty1".to_string()],
            ppids: vec![1, 2],
            sids: vec![1000],
            older_than: Some(60),
            runstates: vec!['R', 'S'],
            ignore_ancestors: true,
        };

        assert_eq!(filter.euids, vec![1000, 1001]);
        assert_eq!(filter.uids, vec![0]);
        assert_eq!(filter.gids, vec![100, 200]);
        assert_eq!(filter.pgroups, vec![100]);
        assert_eq!(filter.ttys, vec!["pts/0".to_string(), "tty1".to_string()]);
        assert_eq!(filter.ppids, vec![1, 2]);
        assert_eq!(filter.sids, vec![1000]);
        assert_eq!(filter.older_than, Some(60));
        assert_eq!(filter.runstates, vec!['R', 'S']);
        assert!(filter.ignore_ancestors);
    }

    #[test]
    fn test_process_filter_clone() {
        let filter = ProcessFilter {
            euids: vec![1000],
            uids: vec![0],
            gids: vec![100],
            pgroups: vec![100],
            ttys: vec!["pts/0".to_string()],
            ppids: vec![1],
            sids: vec![1000],
            older_than: Some(120),
            runstates: vec!['R'],
            ignore_ancestors: true,
        };

        let cloned = filter.clone();
        assert_eq!(cloned.euids, filter.euids);
        assert_eq!(cloned.uids, filter.uids);
        assert_eq!(cloned.gids, filter.gids);
        assert_eq!(cloned.pgroups, filter.pgroups);
        assert_eq!(cloned.ttys, filter.ttys);
        assert_eq!(cloned.ppids, filter.ppids);
        assert_eq!(cloned.sids, filter.sids);
        assert_eq!(cloned.older_than, filter.older_than);
        assert_eq!(cloned.runstates, filter.runstates);
        assert_eq!(cloned.ignore_ancestors, filter.ignore_ancestors);
    }

    // 测试 MatchResult 结构
    #[test]
    fn test_match_result_creation() {
        let result = MatchResult {
            pid: 1234,
            name: "bash".to_string(),
            cmdline: "/bin/bash -l".to_string(),
            start_time: 1000000,
        };

        assert_eq!(result.pid, 1234);
        assert_eq!(result.name, "bash");
        assert_eq!(result.cmdline, "/bin/bash -l");
        assert_eq!(result.start_time, 1000000);
    }

    #[test]
    fn test_match_result_clone() {
        let result = MatchResult {
            pid: 5678,
            name: "vim".to_string(),
            cmdline: "vim test.txt".to_string(),
            start_time: 2000000,
        };

        let cloned = result.clone();
        assert_eq!(cloned.pid, result.pid);
        assert_eq!(cloned.name, result.name);
        assert_eq!(cloned.cmdline, result.cmdline);
        assert_eq!(cloned.start_time, result.start_time);
    }

    #[test]
    fn test_match_result_debug() {
        let result = MatchResult {
            pid: 1,
            name: "init".to_string(),
            cmdline: "/sbin/init".to_string(),
            start_time: 0,
        };

        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("pid: 1"));
        assert!(debug_str.contains("init"));
    }

    // 测试 PidFileOptions 结构
    #[test]
    fn test_pidfile_options_default() {
        let options = PidFileOptions::default();
        assert!(options.pidfile.is_none());
        assert!(!options.check_lock);
    }

    #[test]
    fn test_pidfile_options_with_values() {
        let options = PidFileOptions {
            pidfile: Some("/var/run/test.pid".to_string()),
            check_lock: true,
        };

        assert_eq!(options.pidfile, Some("/var/run/test.pid".to_string()));
        assert!(options.check_lock);
    }

    #[test]
    fn test_pidfile_options_clone() {
        let options = PidFileOptions {
            pidfile: Some("/var/run/daemon.pid".to_string()),
            check_lock: true,
        };

        let cloned = options.clone();
        assert_eq!(cloned.pidfile, options.pidfile);
        assert_eq!(cloned.check_lock, options.check_lock);
    }

    #[test]
    fn test_pidfile_options_debug() {
        let options = PidFileOptions {
            pidfile: Some("/var/run/test.pid".to_string()),
            check_lock: false,
        };

        let debug_str = format!("{:?}", options);
        assert!(debug_str.contains("pidfile"));
        assert!(debug_str.contains("/var/run/test.pid"));
        assert!(debug_str.contains("check_lock"));
    }

    // ==================== NamespaceFilter 测试 ====================

    #[test]
    fn test_namespace_filter_default() {
        let filter = NamespaceFilter::default();
        assert!(filter.ns_pid.is_none());
        assert!(filter.ns_list.is_empty());
        assert!(filter.cgroups.is_empty());
    }

    #[test]
    fn test_namespace_filter_with_values() {
        let filter = NamespaceFilter {
            ns_pid: Some(1),
            ns_list: vec!["net".to_string(), "pid".to_string()],
            cgroups: vec!["/user.slice".to_string()],
        };

        assert_eq!(filter.ns_pid, Some(1));
        assert_eq!(filter.ns_list, vec!["net", "pid"]);
        assert_eq!(filter.cgroups, vec!["/user.slice"]);
    }

    #[test]
    fn test_namespace_filter_clone() {
        let filter = NamespaceFilter {
            ns_pid: Some(100),
            ns_list: vec!["ipc".to_string(), "mnt".to_string()],
            cgroups: vec!["/system.slice".to_string()],
        };

        let cloned = filter.clone();
        assert_eq!(cloned.ns_pid, filter.ns_pid);
        assert_eq!(cloned.ns_list, filter.ns_list);
        assert_eq!(cloned.cgroups, filter.cgroups);
    }

    #[test]
    fn test_namespace_filter_debug() {
        let filter = NamespaceFilter {
            ns_pid: Some(1),
            ns_list: vec!["net".to_string()],
            cgroups: vec!["/user.slice".to_string()],
        };

        let debug_str = format!("{:?}", filter);
        assert!(debug_str.contains("ns_pid"));
        assert!(debug_str.contains("ns_list"));
        assert!(debug_str.contains("cgroups"));
    }

    #[test]
    fn test_valid_namespaces_constant() {
        assert_eq!(VALID_NAMESPACES.len(), 6);
        assert!(VALID_NAMESPACES.contains(&"ipc"));
        assert!(VALID_NAMESPACES.contains(&"mnt"));
        assert!(VALID_NAMESPACES.contains(&"net"));
        assert!(VALID_NAMESPACES.contains(&"pid"));
        assert!(VALID_NAMESPACES.contains(&"user"));
        assert!(VALID_NAMESPACES.contains(&"uts"));
    }

    #[test]
    fn test_default_namespaces_constant() {
        assert_eq!(DEFAULT_NAMESPACES.len(), 6);
        assert_eq!(VALID_NAMESPACES, DEFAULT_NAMESPACES);
    }
}
