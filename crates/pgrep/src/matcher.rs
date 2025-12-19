//! 进程匹配
//!
//! 实现进程名和命令行的匹配逻辑。
//!
//! # 需求
//!
//! - 需求 1.1: 正则表达式匹配
//! - 需求 1.2: 基本匹配功能
//! - 需求 3.1: 匹配完整命令行
//! - 需求 3.2: 精确匹配
//! - 需求 3.3: 忽略大小写匹配
//! - 需求 3.6: 启动时间过滤
//! - 需求 4.1-4.5: 过滤条件

use regex::{Regex, RegexBuilder};
use std::fs;

use crate::config::Config;
use crate::error::{PgrepError, Result};
use crate::types::{MatchMode, NamespaceFilter, ProcessFilter};

/// 进程信息（用于匹配）
///
/// 包含匹配所需的进程属性。
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    /// 进程 ID
    pub pid: i32,
    /// 进程名（comm）
    pub name: String,
    /// 完整命令行
    pub cmdline: String,
    /// 启动时间
    pub start_time: u64,
    /// 有效用户 ID
    pub euid: u32,
    /// 真实用户 ID
    pub uid: u32,
    /// 真实组 ID
    pub rgid: u32,
    /// 进程组 ID
    pub pgrp: i32,
    /// 终端
    pub tty: String,
    /// 父进程 ID
    pub ppid: i32,
    /// 会话 ID
    pub sid: i32,
    /// 进程状态（需求 4.8）
    /// D: 不可中断睡眠, I: 空闲, R: 运行, S: 可中断睡眠,
    /// T: 停止, t: 跟踪停止, W: 分页, X: 死亡, Z: 僵尸
    pub state: char,
}

/// 进程匹配器
///
/// 根据配置的模式和过滤条件匹配进程。
///
/// # 需求
///
/// - 需求 1.2: 正则表达式匹配
/// - 需求 3.1: 匹配完整命令行
/// - 需求 3.2: 精确匹配
/// - 需求 3.3: 忽略大小写匹配
/// - 需求 4.8: 运行状态过滤
/// - 需求 4.9: 排除祖先进程
/// - 需求 6.1: 命名空间过滤
/// - 需求 6.2: 命名空间类型列表
/// - 需求 6.3: cgroup 过滤
#[derive(Debug)]
pub struct ProcessMatcher {
    /// 编译后的正则表达式
    pattern: Option<Regex>,
    /// 原始模式字符串（用于精确匹配）
    pattern_str: String,
    /// 匹配模式：进程名或完整命令行
    match_mode: MatchMode,
    /// 是否精确匹配
    exact: bool,
    /// 是否忽略大小写
    ignore_case: bool,
    /// 过滤条件
    filter: ProcessFilter,
    /// 命名空间过滤条件
    ns_filter: NamespaceFilter,
    /// 是否反向匹配
    invert: bool,
    /// 祖先进程 PID 集合（用于排除祖先进程）
    ancestor_pids: std::collections::HashSet<i32>,
    /// 目标进程的命名空间 inode（用于命名空间比较）
    target_ns_inodes: std::collections::HashMap<String, u64>,
}

impl ProcessMatcher {
    /// 创建新的进程匹配器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 返回
    ///
    /// 成功时返回 `ProcessMatcher`，失败时返回 `PgrepError::InvalidRegex`
    ///
    /// # 需求
    ///
    /// - 需求 1.2: 正则表达式匹配
    /// - 需求 3.3: 忽略大小写匹配
    /// - 需求 4.9: 排除祖先进程
    /// - 需求 6.1: 命名空间过滤
    pub fn new(config: &Config) -> Result<Self> {
        let pattern = if config.pattern.is_empty() {
            None
        } else if config.exact {
            // 精确匹配模式下不需要编译正则表达式
            None
        } else {
            // 使用 RegexBuilder 编译正则表达式，支持忽略大小写
            Some(
                RegexBuilder::new(&config.pattern)
                    .case_insensitive(config.ignore_case)
                    .build()
                    .map_err(|e| PgrepError::InvalidRegex(e.to_string()))?,
            )
        };

        // 如果需要排除祖先进程，获取祖先进程链
        let ancestor_pids = if config.filter.ignore_ancestors {
            get_ancestor_pids()
        } else {
            std::collections::HashSet::new()
        };

        // 如果指定了 --ns 选项，获取目标进程的命名空间 inode
        let target_ns_inodes = if let Some(ns_pid) = config.ns_filter.ns_pid {
            get_process_ns_inodes(ns_pid, &config.ns_filter.ns_list)
        } else {
            std::collections::HashMap::new()
        };

        Ok(Self {
            pattern,
            pattern_str: config.pattern.clone(),
            match_mode: config.match_mode,
            exact: config.exact,
            ignore_case: config.ignore_case,
            filter: config.filter.clone(),
            ns_filter: config.ns_filter.clone(),
            invert: config.invert,
            ancestor_pids,
            target_ns_inodes,
        })
    }

    /// 匹配进程
    ///
    /// 检查进程是否匹配配置的模式和过滤条件。
    ///
    /// # 参数
    ///
    /// * `process` - 进程信息
    ///
    /// # 返回
    ///
    /// 如果进程匹配则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 返回匹配进程名的所有 PID
    /// - 需求 1.2: 正则表达式匹配
    pub fn matches(&self, process: &ProcessInfo) -> bool {
        // 首先检查过滤条件
        if !self.passes_filter(process) {
            return false;
        }

        // 如果没有模式，只检查过滤条件
        if self.pattern_str.is_empty() {
            return !self.invert;
        }

        // 根据匹配模式选择匹配目标
        let matched = match self.match_mode {
            MatchMode::ProcessName => self.matches_name(&process.name),
            MatchMode::FullCommand => self.matches_cmdline(&process.cmdline),
        };

        // 应用反向匹配
        if self.invert {
            !matched
        } else {
            matched
        }
    }

    /// 匹配进程名
    ///
    /// # 参数
    ///
    /// * `name` - 进程名
    ///
    /// # 返回
    ///
    /// 如果进程名匹配则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 正则表达式匹配
    /// - 需求 3.2: 精确匹配
    /// - 需求 3.3: 忽略大小写匹配
    fn matches_name(&self, name: &str) -> bool {
        if self.exact {
            // 精确匹配：进程名必须完全等于模式
            if self.ignore_case {
                name.eq_ignore_ascii_case(&self.pattern_str)
            } else {
                name == self.pattern_str
            }
        } else if let Some(ref regex) = self.pattern {
            // 正则表达式匹配（已在构建时设置 case_insensitive）
            regex.is_match(name)
        } else {
            false
        }
    }

    /// 匹配命令行
    ///
    /// # 参数
    ///
    /// * `cmdline` - 完整命令行
    ///
    /// # 返回
    ///
    /// 如果命令行匹配则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 3.1: 匹配完整命令行
    /// - 需求 3.3: 忽略大小写匹配
    fn matches_cmdline(&self, cmdline: &str) -> bool {
        if self.exact {
            // 精确匹配：命令行必须完全等于模式
            if self.ignore_case {
                cmdline.eq_ignore_ascii_case(&self.pattern_str)
            } else {
                cmdline == self.pattern_str
            }
        } else if let Some(ref regex) = self.pattern {
            // 正则表达式匹配（已在构建时设置 case_insensitive）
            regex.is_match(cmdline)
        } else {
            false
        }
    }

    /// 检查过滤条件
    ///
    /// 检查进程是否满足所有配置的过滤条件。
    /// 所有条件必须同时满足（AND 逻辑）。
    ///
    /// # 参数
    ///
    /// * `process` - 进程信息
    ///
    /// # 返回
    ///
    /// 如果进程满足所有过滤条件则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 3.6: 按启动时间过滤
    /// - 需求 4.1: 按有效用户过滤
    /// - 需求 4.2: 按真实用户过滤
    /// - 需求 4.3: 按进程组过滤
    /// - 需求 4.4: 按真实组 ID 过滤
    /// - 需求 4.5: 按终端过滤
    /// - 需求 4.6: 按父进程过滤
    /// - 需求 4.8: 按运行状态过滤
    /// - 需求 4.9: 排除祖先进程
    /// - 需求 6.1: 按命名空间过滤
    /// - 需求 6.3: 按 cgroup 过滤
    fn passes_filter(&self, process: &ProcessInfo) -> bool {
        // 检查是否为祖先进程（需求 4.9）
        if self.filter.ignore_ancestors && self.ancestor_pids.contains(&process.pid) {
            return false;
        }

        // 检查有效用户（需求 4.1）
        if !self.filter.euids.is_empty() && !self.filter.euids.contains(&process.euid) {
            return false;
        }

        // 检查真实用户（需求 4.2）
        if !self.filter.uids.is_empty() && !self.filter.uids.contains(&process.uid) {
            return false;
        }

        // 检查真实组 ID（需求 4.4）
        if !self.filter.gids.is_empty() && !self.filter.gids.contains(&process.rgid) {
            return false;
        }

        // 检查进程组（需求 4.3）
        if !self.filter.pgroups.is_empty() && !self.filter.pgroups.contains(&process.pgrp) {
            return false;
        }

        // 检查终端（需求 4.5）
        if !self.filter.ttys.is_empty() && !self.matches_tty(&process.tty) {
            return false;
        }

        // 检查父进程（需求 4.6）
        if !self.filter.ppids.is_empty() && !self.filter.ppids.contains(&process.ppid) {
            return false;
        }

        // 检查会话
        if !self.filter.sids.is_empty() && !self.filter.sids.contains(&process.sid) {
            return false;
        }

        // 检查运行状态（需求 4.8）
        if !self.filter.runstates.is_empty() && !self.filter.runstates.contains(&process.state) {
            return false;
        }

        // 检查启动时间（需求 3.6）
        if let Some(older_than) = self.filter.older_than {
            if !self.is_older_than(process.start_time, older_than) {
                return false;
            }
        }

        // 检查命名空间（需求 6.1, 6.2）
        if !self.passes_ns_filter(process.pid) {
            return false;
        }

        // 检查 cgroup（需求 6.3）
        if !self.passes_cgroup_filter(process.pid) {
            return false;
        }

        true
    }

    /// 检查命名空间过滤条件
    ///
    /// 比较进程的命名空间与目标进程的命名空间是否相同。
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    ///
    /// # 返回
    ///
    /// 如果进程满足命名空间过滤条件则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 6.1: 匹配同一命名空间的进程
    /// - 需求 6.2: 指定命名空间类型
    fn passes_ns_filter(&self, pid: i32) -> bool {
        // 如果没有指定 --ns 选项，不过滤
        if self.ns_filter.ns_pid.is_none() {
            return true;
        }

        // 如果目标进程的命名空间 inode 为空，不过滤
        if self.target_ns_inodes.is_empty() {
            return true;
        }

        // 获取当前进程的命名空间 inode
        let process_ns_inodes = get_process_ns_inodes(pid, &self.ns_filter.ns_list);

        // 比较所有指定的命名空间
        for (ns_type, target_inode) in &self.target_ns_inodes {
            match process_ns_inodes.get(ns_type) {
                Some(process_inode) if process_inode == target_inode => continue,
                _ => return false,
            }
        }

        true
    }

    /// 检查 cgroup 过滤条件
    ///
    /// 检查进程是否属于指定的 cgroup v2。
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    ///
    /// # 返回
    ///
    /// 如果进程满足 cgroup 过滤条件则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 6.3: 匹配 cgroup v2 名称
    fn passes_cgroup_filter(&self, pid: i32) -> bool {
        // 如果没有指定 --cgroup 选项，不过滤
        if self.ns_filter.cgroups.is_empty() {
            return true;
        }

        // 获取进程的 cgroup
        let process_cgroup = match get_process_cgroup(pid) {
            Some(cgroup) => cgroup,
            None => return false,
        };

        // 检查进程的 cgroup 是否匹配任一指定的 cgroup
        for cgroup in &self.ns_filter.cgroups {
            if process_cgroup.contains(cgroup) {
                return true;
            }
        }

        false
    }

    /// 检查进程是否启动超过指定秒数
    ///
    /// # 参数
    ///
    /// * `start_time` - 进程启动时间（jiffies，自系统启动以来的时钟滴答数）
    /// * `older_than` - 阈值秒数
    ///
    /// # 返回
    ///
    /// 如果进程启动时间超过指定秒数则返回 `true`
    ///
    /// # 需求
    ///
    /// - 需求 3.6: 选择启动超过指定秒数的进程
    fn is_older_than(&self, start_time: u64, older_than: u64) -> bool {
        // 获取系统运行时间（秒）
        let uptime_secs = match get_uptime_secs() {
            Some(uptime) => uptime,
            None => return true, // 无法获取系统运行时间时，不过滤
        };

        // 获取时钟频率（每秒时钟滴答数）
        let clock_ticks = get_clock_ticks();

        // 计算进程启动时的系统运行时间（秒）
        let process_start_secs = start_time as f64 / clock_ticks as f64;

        // 计算进程已运行的秒数
        let elapsed_secs = uptime_secs - process_start_secs;

        // 检查是否超过阈值
        elapsed_secs >= older_than as f64
    }

    /// 匹配终端
    ///
    /// 检查进程的终端是否在过滤列表中。
    fn matches_tty(&self, tty: &str) -> bool {
        for filter_tty in &self.filter.ttys {
            // 支持多种终端名称格式
            if tty == filter_tty
                || tty.ends_with(filter_tty)
                || filter_tty.ends_with(tty)
                || tty.contains(filter_tty)
            {
                return true;
            }
        }
        false
    }
}

/// 获取系统运行时间（秒）
///
/// 从 `/proc/uptime` 读取系统运行时间。
///
/// # 返回
///
/// 成功时返回系统运行时间（秒），失败时返回 `None`
fn get_uptime_secs() -> Option<f64> {
    let content = fs::read_to_string("/proc/uptime").ok()?;
    let uptime_str = content.split_whitespace().next()?;
    uptime_str.parse().ok()
}

/// 获取系统时钟频率（每秒时钟滴答数）
///
/// 使用 `sysconf(_SC_CLK_TCK)` 获取时钟频率。
///
/// # 返回
///
/// 时钟频率，默认为 100（Linux 默认值）
fn get_clock_ticks() -> u64 {
    // 使用 libc 的 sysconf 获取时钟频率
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks > 0 {
        ticks as u64
    } else {
        100 // Linux 默认值
    }
}

/// 获取当前进程的祖先进程链
///
/// 从当前进程开始，沿着父进程链向上遍历，直到 PID 1（init 进程）。
/// 返回的集合包含当前进程自身及其所有祖先进程的 PID。
///
/// # 返回
///
/// 包含当前进程及其所有祖先进程 PID 的集合
///
/// # 需求
///
/// - 需求 4.9: 排除自身祖先进程
pub fn get_ancestor_pids() -> std::collections::HashSet<i32> {
    use std::collections::HashSet;

    let mut ancestors = HashSet::new();
    let mut current_pid = std::process::id() as i32;

    // 添加当前进程自身
    ancestors.insert(current_pid);

    // 沿着父进程链向上遍历
    while current_pid > 1 {
        match get_ppid(current_pid) {
            Some(ppid) if ppid > 0 => {
                ancestors.insert(ppid);
                current_pid = ppid;
            }
            _ => break,
        }
    }

    ancestors
}

/// 获取指定进程的父进程 ID
///
/// 从 `/proc/[pid]/stat` 读取父进程 ID。
///
/// # 参数
///
/// * `pid` - 进程 ID
///
/// # 返回
///
/// 成功时返回父进程 ID，失败时返回 `None`
fn get_ppid(pid: i32) -> Option<i32> {
    let stat_path = format!("/proc/{}/stat", pid);
    let content = fs::read_to_string(stat_path).ok()?;

    // /proc/[pid]/stat 格式：pid (comm) state ppid ...
    // 需要找到最后一个 ')' 来正确解析，因为 comm 可能包含空格和括号
    let close_paren = content.rfind(')')?;
    let after_comm = &content[close_paren + 2..]; // 跳过 ") "
    let fields: Vec<&str> = after_comm.split_whitespace().collect();

    // fields[0] 是 state，fields[1] 是 ppid
    if fields.len() >= 2 {
        fields[1].parse().ok()
    } else {
        None
    }
}

/// 获取进程的命名空间 inode
///
/// 从 `/proc/[pid]/ns/` 目录读取指定命名空间的 inode。
///
/// # 参数
///
/// * `pid` - 进程 ID
/// * `ns_list` - 要获取的命名空间类型列表
///
/// # 返回
///
/// 命名空间类型到 inode 的映射
///
/// # 需求
///
/// - 需求 6.1: 命名空间比较
/// - 需求 6.2: 命名空间类型列表
pub fn get_process_ns_inodes(
    pid: i32,
    ns_list: &[String],
) -> std::collections::HashMap<String, u64> {
    use std::collections::HashMap;

    let mut ns_inodes = HashMap::new();

    for ns_type in ns_list {
        let ns_path = format!("/proc/{}/ns/{}", pid, ns_type);
        if let Some(inode) = get_ns_inode(&ns_path) {
            ns_inodes.insert(ns_type.clone(), inode);
        }
    }

    ns_inodes
}

/// 获取命名空间链接的 inode
///
/// 从 `/proc/[pid]/ns/[type]` 符号链接读取 inode。
/// 链接目标格式为 `type:[inode]`，例如 `net:[4026531840]`。
///
/// # 参数
///
/// * `path` - 命名空间链接路径
///
/// # 返回
///
/// 成功时返回 inode，失败时返回 `None`
fn get_ns_inode(path: &str) -> Option<u64> {
    let link_target = fs::read_link(path).ok()?;
    let target_str = link_target.to_string_lossy();

    // 解析格式 "type:[inode]"
    let start = target_str.find('[')?;
    let end = target_str.find(']')?;
    let inode_str = &target_str[start + 1..end];
    inode_str.parse().ok()
}

/// 获取进程的 cgroup
///
/// 从 `/proc/[pid]/cgroup` 读取 cgroup v2 信息。
///
/// # 参数
///
/// * `pid` - 进程 ID
///
/// # 返回
///
/// 成功时返回 cgroup 路径，失败时返回 `None`
///
/// # 需求
///
/// - 需求 6.3: cgroup v2 匹配
pub fn get_process_cgroup(pid: i32) -> Option<String> {
    let cgroup_path = format!("/proc/{}/cgroup", pid);
    let content = fs::read_to_string(cgroup_path).ok()?;

    // cgroup v2 格式：0::/path
    // cgroup v1 格式：hierarchy-ID:controller-list:cgroup-path
    for line in content.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 {
            // cgroup v2: 第一个字段是 "0"，第二个字段为空
            if parts[0] == "0" && parts[1].is_empty() {
                return Some(parts[2].to_string());
            }
        }
    }

    // 如果没有找到 cgroup v2，返回第一行的 cgroup 路径
    content.lines().next().and_then(|line| {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 {
            Some(parts[2].to_string())
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{OutputFormat, SelectMode};

    /// 创建测试用的配置
    fn make_config(pattern: &str) -> Config {
        Config {
            pattern: pattern.to_string(),
            match_mode: MatchMode::ProcessName,
            exact: false,
            ignore_case: false,
            output_format: OutputFormat::PidOnly,
            select_mode: SelectMode::All,
            filter: ProcessFilter::default(),
            delimiter: "\n".to_string(),
            invert: false,
            lightweight: false,
            pidfile_options: crate::types::PidFileOptions::default(),
            ns_filter: crate::types::NamespaceFilter::default(),
            signal: None,
        }
    }

    /// 创建测试用的进程信息
    fn make_process(pid: i32, name: &str, cmdline: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            name: name.to_string(),
            cmdline: cmdline.to_string(),
            start_time: 1000,
            euid: 1000,
            uid: 1000,
            rgid: 1000,
            pgrp: 1000,
            tty: "pts/0".to_string(),
            ppid: 1,
            sid: 1000,
            state: 'S', // 默认为可中断睡眠状态
        }
    }

    // ==================== 正则匹配测试 ====================

    #[test]
    fn test_regex_match_simple() {
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_regex_match_partial() {
        let config = make_config("ba");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_regex_match_pattern() {
        let config = make_config("ba.*");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_regex_no_match() {
        let config = make_config("zsh");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_invalid_regex() {
        let config = make_config("[invalid");
        let result = ProcessMatcher::new(&config);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PgrepError::InvalidRegex(_)));
    }

    // ==================== 精确匹配测试 ====================

    #[test]
    fn test_exact_match_success() {
        let mut config = make_config("bash");
        config.exact = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_exact_match_failure_partial() {
        let mut config = make_config("ba");
        config.exact = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_exact_match_failure_different() {
        let mut config = make_config("zsh");
        config.exact = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));
    }

    // ==================== 命令行匹配测试 ====================

    #[test]
    fn test_cmdline_match() {
        let mut config = make_config("/bin/bash");
        config.match_mode = MatchMode::FullCommand;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash -l");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_cmdline_match_with_args() {
        let mut config = make_config("-l");
        config.match_mode = MatchMode::FullCommand;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash -l");
        assert!(matcher.matches(&process));
    }

    // ==================== 反向匹配测试 ====================

    #[test]
    fn test_invert_match() {
        let mut config = make_config("bash");
        config.invert = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));

        let process2 = make_process(5678, "zsh", "/bin/zsh");
        assert!(matcher.matches(&process2));
    }

    // ==================== 过滤条件测试 ====================

    #[test]
    fn test_filter_euid() {
        let mut config = make_config("bash");
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.euid = 1000;
        assert!(matcher.matches(&process));

        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_uid() {
        let mut config = make_config("bash");
        config.filter.uids = vec![0];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.uid = 0;
        assert!(matcher.matches(&process));

        process.uid = 1000;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_gid() {
        let mut config = make_config("bash");
        config.filter.gids = vec![100];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.rgid = 100;
        assert!(matcher.matches(&process));

        process.rgid = 200;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_gid_multiple() {
        let mut config = make_config("bash");
        config.filter.gids = vec![100, 200, 300];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.rgid = 100;
        assert!(matcher.matches(&process));

        process.rgid = 200;
        assert!(matcher.matches(&process));

        process.rgid = 300;
        assert!(matcher.matches(&process));

        process.rgid = 400;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_gid_with_other_filters() {
        let mut config = make_config("bash");
        config.filter.gids = vec![100];
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.rgid = 100;
        process.euid = 1000;
        assert!(matcher.matches(&process));

        // 不满足 gid 条件
        process.rgid = 200;
        assert!(!matcher.matches(&process));

        // 不满足 euid 条件
        process.rgid = 100;
        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_pgroup() {
        let mut config = make_config("bash");
        config.filter.pgroups = vec![100, 200];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.pgrp = 100;
        assert!(matcher.matches(&process));

        process.pgrp = 200;
        assert!(matcher.matches(&process));

        process.pgrp = 300;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_tty() {
        let mut config = make_config("bash");
        config.filter.ttys = vec!["pts/0".to_string()];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.tty = "pts/0".to_string();
        assert!(matcher.matches(&process));

        process.tty = "pts/1".to_string();
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_ppid() {
        let mut config = make_config("bash");
        config.filter.ppids = vec![1];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.ppid = 1;
        assert!(matcher.matches(&process));

        process.ppid = 2;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_sid() {
        let mut config = make_config("bash");
        config.filter.sids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.sid = 1000;
        assert!(matcher.matches(&process));

        process.sid = 2000;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_multiple_conditions() {
        let mut config = make_config("bash");
        config.filter.euids = vec![1000];
        config.filter.ppids = vec![1];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.euid = 1000;
        process.ppid = 1;
        assert!(matcher.matches(&process));

        // 只满足一个条件
        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    // ==================== 空模式测试 ====================

    #[test]
    fn test_empty_pattern_with_filter() {
        let mut config = make_config("");
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.euid = 1000;
        assert!(matcher.matches(&process));

        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    // ==================== 忽略大小写测试 ====================

    #[test]
    fn test_ignore_case_regex_match() {
        let mut config = make_config("BASH");
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_regex_match_mixed() {
        let mut config = make_config("BaSh");
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_regex_no_match_without_flag() {
        let config = make_config("BASH");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_exact_match() {
        let mut config = make_config("BASH");
        config.exact = true;
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_exact_match_mixed() {
        let mut config = make_config("BaSh");
        config.exact = true;
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_exact_no_match_without_flag() {
        let mut config = make_config("BASH");
        config.exact = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_cmdline_match() {
        let mut config = make_config("/BIN/BASH");
        config.match_mode = MatchMode::FullCommand;
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash -l");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_cmdline_exact_match() {
        let mut config = make_config("/BIN/BASH -L");
        config.match_mode = MatchMode::FullCommand;
        config.exact = true;
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash -l");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_with_regex_pattern() {
        let mut config = make_config("BA.*");
        config.ignore_case = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let process = make_process(1234, "bash", "/bin/bash");
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_ignore_case_with_invert() {
        let mut config = make_config("BASH");
        config.ignore_case = true;
        config.invert = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 匹配 bash（忽略大小写），但反向匹配，所以不应该匹配
        let process = make_process(1234, "bash", "/bin/bash");
        assert!(!matcher.matches(&process));

        // 不匹配 zsh，反向匹配，所以应该匹配
        let process2 = make_process(5678, "zsh", "/bin/zsh");
        assert!(matcher.matches(&process2));
    }

    // ==================== older 选项测试 ====================

    #[test]
    fn test_get_uptime_secs() {
        // 测试获取系统运行时间
        let uptime = get_uptime_secs();
        assert!(uptime.is_some());
        assert!(uptime.unwrap() > 0.0);
    }

    #[test]
    fn test_get_clock_ticks() {
        // 测试获取时钟频率
        let ticks = get_clock_ticks();
        assert!(ticks > 0);
        // Linux 通常是 100 或 250
        assert!(ticks <= 1000);
    }

    #[test]
    fn test_filter_older_than_old_process() {
        // 测试过滤旧进程：使用很小的 start_time（表示很早启动的进程）
        let mut config = make_config("bash");
        config.filter.older_than = Some(1); // 1 秒
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 创建一个启动时间很早的进程（start_time = 100 jiffies）
        // 这意味着进程在系统启动后很快就启动了，所以运行时间很长
        let mut process = make_process(1234, "bash", "/bin/bash");
        process.start_time = 100; // 很早启动
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_older_than_new_process() {
        // 测试过滤新进程：使用很大的 start_time（表示刚启动的进程）
        let mut config = make_config("bash");
        config.filter.older_than = Some(999999999); // 非常大的阈值
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 创建一个启动时间很早的进程
        let mut process = make_process(1234, "bash", "/bin/bash");
        process.start_time = 100;
        // 由于阈值非常大，进程不太可能运行这么长时间
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_older_than_zero() {
        // 测试 older_than = 0：所有进程都应该匹配
        let mut config = make_config("bash");
        config.filter.older_than = Some(0);
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.start_time = 100;
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_older_than_none() {
        // 测试没有设置 older_than：不应该过滤
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.start_time = 100;
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_older_than_with_other_filters() {
        // 测试 older_than 与其他过滤条件组合
        let mut config = make_config("bash");
        config.filter.older_than = Some(1);
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.start_time = 100;
        process.euid = 1000;
        assert!(matcher.matches(&process));

        // 不满足 euid 条件
        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    // ==================== 运行状态过滤测试 ====================

    #[test]
    fn test_filter_runstates_single() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['S'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'S';
        assert!(matcher.matches(&process));

        process.state = 'R';
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_multiple() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['R', 'S'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'R';
        assert!(matcher.matches(&process));

        process.state = 'S';
        assert!(matcher.matches(&process));

        process.state = 'D';
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_all_valid() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['D', 'I', 'R', 'S', 'T', 't', 'W', 'X', 'Z'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");

        // 测试所有有效状态
        for state in ['D', 'I', 'R', 'S', 'T', 't', 'W', 'X', 'Z'] {
            process.state = state;
            assert!(matcher.matches(&process), "State {} should match", state);
        }
    }

    #[test]
    fn test_filter_runstates_empty() {
        // 空的 runstates 列表不应该过滤任何进程
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'R';
        assert!(matcher.matches(&process));

        process.state = 'S';
        assert!(matcher.matches(&process));

        process.state = 'Z';
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_with_other_filters() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['S'];
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'S';
        process.euid = 1000;
        assert!(matcher.matches(&process));

        // 不满足 state 条件
        process.state = 'R';
        assert!(!matcher.matches(&process));

        // 不满足 euid 条件
        process.state = 'S';
        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_zombie() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['Z'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'Z';
        assert!(matcher.matches(&process));

        process.state = 'S';
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_running() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['R'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'R';
        assert!(matcher.matches(&process));

        process.state = 'S';
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_runstates_stopped() {
        let mut config = make_config("bash");
        config.filter.runstates = vec!['T', 't'];
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1234, "bash", "/bin/bash");
        process.state = 'T';
        assert!(matcher.matches(&process));

        process.state = 't';
        assert!(matcher.matches(&process));

        process.state = 'S';
        assert!(!matcher.matches(&process));
    }

    // ==================== 祖先进程过滤测试 ====================

    #[test]
    fn test_get_ancestor_pids() {
        // 测试获取祖先进程链
        let ancestors = get_ancestor_pids();

        // 应该至少包含当前进程
        let current_pid = std::process::id() as i32;
        assert!(ancestors.contains(&current_pid));

        // 应该包含 PID 1（init 进程）
        assert!(ancestors.contains(&1));

        // 祖先链应该至少有 2 个进程（当前进程和 init）
        assert!(ancestors.len() >= 2);
    }

    #[test]
    fn test_get_ppid() {
        // 测试获取父进程 ID
        let current_pid = std::process::id() as i32;
        let ppid = get_ppid(current_pid);

        // 应该能获取到父进程 ID
        assert!(ppid.is_some());
        assert!(ppid.unwrap() > 0);
    }

    #[test]
    fn test_get_ppid_invalid() {
        // 测试获取不存在进程的父进程 ID
        let ppid = get_ppid(-1);
        assert!(ppid.is_none());

        let ppid = get_ppid(999999999);
        assert!(ppid.is_none());
    }

    #[test]
    fn test_filter_ignore_ancestors_excludes_current() {
        // 测试排除祖先进程：当前进程应该被排除
        let mut config = make_config(".*");
        config.filter.ignore_ancestors = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let current_pid = std::process::id() as i32;
        let mut process = make_process(current_pid, "test", "/test");
        process.pid = current_pid;

        // 当前进程应该被排除
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_ignore_ancestors_excludes_init() {
        // 测试排除祖先进程：init 进程应该被排除
        let mut config = make_config(".*");
        config.filter.ignore_ancestors = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let mut process = make_process(1, "init", "/sbin/init");
        process.pid = 1;

        // init 进程应该被排除
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_ignore_ancestors_allows_non_ancestor() {
        // 测试排除祖先进程：非祖先进程应该被允许
        let mut config = make_config("bash");
        config.filter.ignore_ancestors = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 使用一个不太可能是祖先的 PID
        let mut process = make_process(99999, "bash", "/bin/bash");
        process.pid = 99999;

        // 非祖先进程应该被允许（如果匹配模式）
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_ignore_ancestors_disabled() {
        // 测试不排除祖先进程：当前进程应该被允许
        let mut config = make_config(".*");
        config.filter.ignore_ancestors = false;
        let matcher = ProcessMatcher::new(&config).unwrap();

        let current_pid = std::process::id() as i32;
        let mut process = make_process(current_pid, "test", "/test");
        process.pid = current_pid;

        // 当前进程应该被允许
        assert!(matcher.matches(&process));
    }

    #[test]
    fn test_filter_ignore_ancestors_with_other_filters() {
        // 测试排除祖先进程与其他过滤条件组合
        let mut config = make_config("bash");
        config.filter.ignore_ancestors = true;
        config.filter.euids = vec![1000];
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 非祖先进程，满足 euid 条件
        let mut process = make_process(99999, "bash", "/bin/bash");
        process.pid = 99999;
        process.euid = 1000;
        assert!(matcher.matches(&process));

        // 非祖先进程，不满足 euid 条件
        process.euid = 0;
        assert!(!matcher.matches(&process));
    }

    #[test]
    fn test_filter_ignore_ancestors_empty_when_disabled() {
        // 测试禁用时祖先集合为空
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 祖先集合应该为空
        assert!(matcher.ancestor_pids.is_empty());
    }

    #[test]
    fn test_filter_ignore_ancestors_non_empty_when_enabled() {
        // 测试启用时祖先集合非空
        let mut config = make_config("bash");
        config.filter.ignore_ancestors = true;
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 祖先集合应该非空
        assert!(!matcher.ancestor_pids.is_empty());
    }

    // ==================== 命名空间过滤测试 ====================

    #[test]
    fn test_get_ns_inode_current_process() {
        // 测试获取当前进程的命名空间 inode
        let current_pid = std::process::id() as i32;
        let ns_list = vec!["net".to_string(), "pid".to_string()];
        let ns_inodes = get_process_ns_inodes(current_pid, &ns_list);

        // 应该能获取到命名空间 inode
        assert!(!ns_inodes.is_empty());
        assert!(ns_inodes.contains_key("net"));
        assert!(ns_inodes.contains_key("pid"));
    }

    #[test]
    fn test_get_ns_inode_all_types() {
        // 测试获取所有类型的命名空间 inode
        let current_pid = std::process::id() as i32;
        let ns_list = vec![
            "ipc".to_string(),
            "mnt".to_string(),
            "net".to_string(),
            "pid".to_string(),
            "user".to_string(),
            "uts".to_string(),
        ];
        let ns_inodes = get_process_ns_inodes(current_pid, &ns_list);

        // 应该能获取到所有命名空间 inode
        assert_eq!(ns_inodes.len(), 6);
    }

    #[test]
    fn test_get_ns_inode_invalid_pid() {
        // 测试获取不存在进程的命名空间 inode
        let ns_list = vec!["net".to_string()];
        let ns_inodes = get_process_ns_inodes(-1, &ns_list);

        // 应该返回空映射
        assert!(ns_inodes.is_empty());
    }

    #[test]
    fn test_get_process_cgroup_current() {
        // 测试获取当前进程的 cgroup
        let current_pid = std::process::id() as i32;
        let cgroup = get_process_cgroup(current_pid);

        // 应该能获取到 cgroup
        assert!(cgroup.is_some());
    }

    #[test]
    fn test_get_process_cgroup_invalid_pid() {
        // 测试获取不存在进程的 cgroup
        let cgroup = get_process_cgroup(-1);

        // 应该返回 None
        assert!(cgroup.is_none());
    }

    #[test]
    fn test_ns_filter_disabled() {
        // 测试禁用命名空间过滤
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 目标命名空间 inode 应该为空
        assert!(matcher.target_ns_inodes.is_empty());
    }

    #[test]
    fn test_ns_filter_enabled() {
        // 测试启用命名空间过滤
        let mut config = make_config("bash");
        config.ns_filter.ns_pid = Some(1);
        config.ns_filter.ns_list = vec!["net".to_string()];
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 目标命名空间 inode 应该非空（如果 PID 1 存在）
        // 注意：在某些环境中 PID 1 可能不可访问
        // 所以这里只检查结构是否正确设置
        assert!(matcher.ns_filter.ns_pid.is_some());
    }

    #[test]
    fn test_ns_filter_same_namespace() {
        // 测试同一命名空间的进程匹配
        let current_pid = std::process::id() as i32;
        let mut config = make_config(".*");
        config.ns_filter.ns_pid = Some(current_pid);
        config.ns_filter.ns_list = vec!["net".to_string()];
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 当前进程应该与自己在同一命名空间
        let process = make_process(current_pid, "test", "/test");
        assert!(matcher.passes_ns_filter(current_pid));
    }

    #[test]
    fn test_cgroup_filter_disabled() {
        // 测试禁用 cgroup 过滤
        let config = make_config("bash");
        let matcher = ProcessMatcher::new(&config).unwrap();

        // cgroup 列表应该为空
        assert!(matcher.ns_filter.cgroups.is_empty());
    }

    #[test]
    fn test_cgroup_filter_enabled() {
        // 测试启用 cgroup 过滤
        let mut config = make_config("bash");
        config.ns_filter.cgroups = vec!["/user.slice".to_string()];
        let matcher = ProcessMatcher::new(&config).unwrap();

        // cgroup 列表应该非空
        assert!(!matcher.ns_filter.cgroups.is_empty());
    }

    #[test]
    fn test_cgroup_filter_match() {
        // 测试 cgroup 过滤匹配
        let current_pid = std::process::id() as i32;

        // 获取当前进程的 cgroup
        if let Some(cgroup) = get_process_cgroup(current_pid) {
            let mut config = make_config(".*");
            config.ns_filter.cgroups = vec![cgroup.clone()];
            let matcher = ProcessMatcher::new(&config).unwrap();

            // 当前进程应该匹配自己的 cgroup
            assert!(matcher.passes_cgroup_filter(current_pid));
        }
    }

    #[test]
    fn test_cgroup_filter_no_match() {
        // 测试 cgroup 过滤不匹配
        let current_pid = std::process::id() as i32;
        let mut config = make_config(".*");
        config.ns_filter.cgroups = vec!["/nonexistent/cgroup/path".to_string()];
        let matcher = ProcessMatcher::new(&config).unwrap();

        // 当前进程不应该匹配不存在的 cgroup
        assert!(!matcher.passes_cgroup_filter(current_pid));
    }
}
