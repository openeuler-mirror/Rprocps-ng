//! 运行时配置
//!
//! 定义 pgrep 的运行时配置。

use crate::cli::Cli;
use crate::error::{PgrepError, Result};
use crate::types::{
    MatchMode, NamespaceFilter, OutputFormat, PidFileOptions, ProcessFilter, SelectMode,
    DEFAULT_NAMESPACES, VALID_NAMESPACES,
};

/// 运行时配置
///
/// 包含 pgrep 运行所需的所有配置选项。
/// 可以通过 `Config::from_cli()` 从命令行参数构建。
#[derive(Debug, Clone)]
pub struct Config {
    /// 匹配模式（正则表达式）
    pub pattern: String,
    /// 匹配模式：进程名或完整命令行
    pub match_mode: MatchMode,
    /// 是否精确匹配（需求 3.2）
    pub exact: bool,
    /// 是否忽略大小写（需求 3.3）
    pub ignore_case: bool,
    /// 输出格式（需求 2.1, 2.2）
    pub output_format: OutputFormat,
    /// 选择模式：全部、最新或最旧（需求 3.4, 3.5）
    pub select_mode: SelectMode,
    /// 过滤条件（需求 4.1-4.5）
    pub filter: ProcessFilter,
    /// 输出分隔符（需求 2.3）
    pub delimiter: String,
    /// 是否反向匹配
    pub invert: bool,
    /// 是否显示线程（需求 2.5）
    pub lightweight: bool,
    /// PID 文件选项（需求 5.1, 5.2）
    pub pidfile_options: PidFileOptions,
    /// 命名空间过滤条件（需求 6.1, 6.2, 6.3）
    pub ns_filter: NamespaceFilter,
    /// 信号（需求 7.1，供 pkill 使用）
    pub signal: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            match_mode: MatchMode::default(),
            exact: false,
            ignore_case: false,
            output_format: OutputFormat::default(),
            select_mode: SelectMode::default(),
            filter: ProcessFilter::default(),
            delimiter: "\n".to_string(),
            invert: false,
            lightweight: false,
            pidfile_options: PidFileOptions::default(),
            ns_filter: NamespaceFilter::default(),
            signal: None,
        }
    }
}

impl Config {
    /// 从命令行参数构建配置
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回
    ///
    /// 成功时返回 `Config`，失败时返回 `PgrepError`
    ///
    /// # 需求
    ///
    /// - 需求 2.3: 分隔符选项
    /// - 需求 3.1: 匹配模式选项
    /// - 需求 3.2: 精确匹配选项
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 确定输出格式（需求 2.1, 2.2）
        let output_format = if cli.count {
            OutputFormat::Count
        } else if cli.list_full {
            OutputFormat::PidAndCommand
        } else if cli.list_name {
            OutputFormat::PidAndName
        } else {
            OutputFormat::PidOnly
        };

        // 确定匹配模式（需求 3.1）
        let match_mode = if cli.full {
            MatchMode::FullCommand
        } else {
            MatchMode::ProcessName
        };

        // 确定选择模式（需求 3.3, 3.4）
        let select_mode = if cli.newest {
            SelectMode::Newest
        } else if cli.oldest {
            SelectMode::Oldest
        } else {
            SelectMode::All
        };

        // 构建过滤条件（需求 4.1-4.5）
        let filter = Self::build_filter(cli)?;

        // 获取分隔符（需求 2.3）
        let delimiter = cli.delimiter.clone().unwrap_or_else(|| "\n".to_string());

        // 获取模式
        let pattern = cli.pattern.clone().unwrap_or_default();

        // 构建 PID 文件选项（需求 5.1, 5.2）
        let pidfile_options = PidFileOptions {
            pidfile: cli.pidfile.clone(),
            check_lock: cli.logpidfile,
        };

        // 构建命名空间过滤条件（需求 6.1, 6.2, 6.3）
        let ns_filter = Self::build_ns_filter(cli)?;

        Ok(Self {
            pattern,
            match_mode,
            exact: cli.exact,
            ignore_case: cli.ignore_case,
            output_format,
            select_mode,
            filter,
            delimiter,
            invert: cli.inverse,
            lightweight: cli.lightweight,
            pidfile_options,
            ns_filter,
            signal: cli.signal.clone(),
        })
    }

    /// 构建过滤条件
    fn build_filter(cli: &Cli) -> Result<ProcessFilter> {
        let mut filter = ProcessFilter::default();

        // 解析有效用户（需求 4.1）
        if let Some(ref euid_str) = cli.euid {
            filter.euids = Self::parse_uids(euid_str)?;
        }

        // 解析真实用户（需求 4.2）
        if let Some(ref uid_str) = cli.uid {
            filter.uids = Self::parse_uids(uid_str)?;
        }

        // 解析真实组 ID（需求 4.4）
        if let Some(ref group_str) = cli.group {
            filter.gids = Self::parse_gids(group_str)?;
        }

        // 解析进程组（需求 4.3）
        if let Some(ref pgroup_str) = cli.pgroup {
            filter.pgroups = Self::parse_ids(pgroup_str)?;
        }

        // 解析终端（需求 4.4）
        if let Some(ref terminal_str) = cli.terminal {
            filter.ttys = Self::parse_ttys(terminal_str);
        }

        // 解析父进程（需求 4.5）
        if let Some(ref parent_str) = cli.parent {
            filter.ppids = Self::parse_ids(parent_str)?;
        }

        // 解析会话
        if let Some(ref session_str) = cli.session {
            filter.sids = Self::parse_ids(session_str)?;
        }

        // 设置启动时间阈值（需求 3.6）
        filter.older_than = cli.older;

        // 解析运行状态（需求 4.8）
        if let Some(ref runstates_str) = cli.runstates {
            filter.runstates = Self::parse_runstates(runstates_str)?;
        }

        // 设置排除祖先进程选项（需求 4.9）
        filter.ignore_ancestors = cli.ignore_ancestors;

        Ok(filter)
    }

    /// 解析运行状态列表
    ///
    /// 有效状态：D（不可中断睡眠）、I（空闲）、R（运行）、S（可中断睡眠）、
    /// T（停止）、t（跟踪停止）、W（分页）、X（死亡）、Z（僵尸）
    fn parse_runstates(s: &str) -> Result<Vec<char>> {
        let valid_states = ['D', 'I', 'R', 'S', 'T', 't', 'W', 'X', 'Z'];
        let mut states = Vec::new();

        for c in s.chars() {
            // 跳过逗号分隔符
            if c == ',' {
                continue;
            }
            if valid_states.contains(&c) {
                if !states.contains(&c) {
                    states.push(c);
                }
            } else {
                return Err(PgrepError::InvalidRunstate(c.to_string()));
            }
        }

        Ok(states)
    }

    /// 解析用户 ID 列表
    ///
    /// 支持用户名和数字 UID，以逗号分隔
    fn parse_uids(s: &str) -> Result<Vec<u32>> {
        let mut uids = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            // 尝试解析为数字
            if let Ok(uid) = part.parse::<u32>() {
                uids.push(uid);
            } else {
                // 尝试查找用户名
                if let Some(uid) = Self::lookup_user(part) {
                    uids.push(uid);
                } else {
                    return Err(PgrepError::InvalidUser(part.to_string()));
                }
            }
        }
        Ok(uids)
    }

    /// 解析 ID 列表（进程组、父进程、会话）
    fn parse_ids(s: &str) -> Result<Vec<i32>> {
        let mut ids = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match part.parse::<i32>() {
                Ok(id) => ids.push(id),
                Err(_) => {
                    return Err(PgrepError::InvalidArgument(format!(
                        "invalid number: {}",
                        part
                    )))
                }
            }
        }
        Ok(ids)
    }

    /// 解析终端列表
    fn parse_ttys(s: &str) -> Vec<String> {
        s.split(',')
            .map(|part| {
                let part = part.trim();
                // 规范化终端名称
                if let Some(stripped) = part.strip_prefix("/dev/") {
                    stripped.to_string()
                } else {
                    part.to_string()
                }
            })
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// 查找用户名对应的 UID
    fn lookup_user(name: &str) -> Option<u32> {
        use std::ffi::CString;

        let c_name = CString::new(name).ok()?;

        // 使用 libc 的 getpwnam 查找用户
        unsafe {
            let pwd = libc::getpwnam(c_name.as_ptr());
            if pwd.is_null() {
                None
            } else {
                Some((*pwd).pw_uid)
            }
        }
    }

    /// 解析组 ID 列表
    ///
    /// 支持组名和数字 GID，以逗号分隔
    fn parse_gids(s: &str) -> Result<Vec<u32>> {
        let mut gids = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            // 尝试解析为数字
            if let Ok(gid) = part.parse::<u32>() {
                gids.push(gid);
            } else {
                // 尝试查找组名
                if let Some(gid) = Self::lookup_group(part) {
                    gids.push(gid);
                } else {
                    return Err(PgrepError::InvalidGroup(part.to_string()));
                }
            }
        }
        Ok(gids)
    }

    /// 查找组名对应的 GID
    fn lookup_group(name: &str) -> Option<u32> {
        use std::ffi::CString;

        let c_name = CString::new(name).ok()?;

        // 使用 libc 的 getgrnam 查找组
        unsafe {
            let grp = libc::getgrnam(c_name.as_ptr());
            if grp.is_null() {
                None
            } else {
                Some((*grp).gr_gid)
            }
        }
    }

    /// 构建命名空间过滤条件
    ///
    /// # 需求
    ///
    /// - 需求 6.1: --ns 选项
    /// - 需求 6.2: --nslist 选项
    /// - 需求 6.3: --cgroup 选项
    fn build_ns_filter(cli: &Cli) -> Result<NamespaceFilter> {
        // 解析 --nslist 选项（需求 6.2）
        let ns_list = if let Some(ref nslist_str) = cli.nslist {
            Self::parse_nslist(nslist_str)?
        } else if cli.ns.is_some() {
            // 如果指定了 --ns 但没有 --nslist，使用默认命名空间列表
            DEFAULT_NAMESPACES.iter().map(|s| s.to_string()).collect()
        } else {
            Vec::new()
        };

        // 解析 --cgroup 选项（需求 6.3）
        let cgroups = if let Some(ref cgroup_str) = cli.cgroup {
            Self::parse_cgroups(cgroup_str)
        } else {
            Vec::new()
        };

        Ok(NamespaceFilter {
            ns_pid: cli.ns,
            ns_list,
            cgroups,
        })
    }

    /// 解析命名空间类型列表
    ///
    /// 有效值：ipc, mnt, net, pid, user, uts
    fn parse_nslist(s: &str) -> Result<Vec<String>> {
        let mut ns_list = Vec::new();
        for part in s.split(',') {
            let part = part.trim().to_lowercase();
            if part.is_empty() {
                continue;
            }
            if VALID_NAMESPACES.contains(&part.as_str()) {
                if !ns_list.contains(&part) {
                    ns_list.push(part);
                }
            } else {
                return Err(PgrepError::InvalidArgument(format!(
                    "invalid namespace: {}",
                    part
                )));
            }
        }
        Ok(ns_list)
    }

    /// 解析 cgroup 名称列表
    fn parse_cgroups(s: &str) -> Vec<String> {
        s.split(',')
            .map(|part| part.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}
