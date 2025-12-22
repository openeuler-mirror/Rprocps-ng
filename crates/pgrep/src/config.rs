//! 运行时配置
//!
//! 将命令行参数转换为运行时配置结构。

use crate::cli::Cli;
use crate::error::{PgrepError, Result};
use crate::types::{
    MatchMode, NamespaceFilter, OutputFormat, PidFileOptions, ProcessFilter, SelectMode,
    DEFAULT_NAMESPACES, VALID_NAMESPACES,
};

/// 运行时配置
///
/// 包含 pgrep 命令执行所需的所有配置选项，从 [`Cli`] 构建。
#[derive(Debug, Clone)]
pub struct Config {
    /// 匹配模式（正则表达式）
    pub pattern: String,
    /// 匹配模式：进程名或完整命令行
    pub match_mode: MatchMode,
    /// 是否精确匹配（-x 选项）
    pub exact: bool,
    /// 是否忽略大小写（-i 选项）
    pub ignore_case: bool,
    /// 输出格式（-l, -a, -c 选项）
    pub output_format: OutputFormat,
    /// 选择模式：全部、最新或最旧（-n, -o 选项）
    pub select_mode: SelectMode,
    /// 过滤条件
    pub filter: ProcessFilter,
    /// 输出分隔符（-d 选项）
    pub delimiter: String,
    /// 是否反向匹配（-v 选项）
    pub invert: bool,
    /// 是否显示线程（-w 选项）
    pub lightweight: bool,
    /// PID 文件选项（-F, -L 选项）
    pub pidfile_options: PidFileOptions,
    /// 命名空间过滤条件（--ns, --nslist, --cgroup 选项）
    pub ns_filter: NamespaceFilter,
    /// 信号（--signal 选项，供 pkill 使用）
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
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 确定输出格式
        let output_format = if cli.count {
            OutputFormat::Count
        } else if cli.list_full {
            OutputFormat::PidAndCommand
        } else if cli.list_name {
            OutputFormat::PidAndName
        } else {
            OutputFormat::PidOnly
        };

        let match_mode = if cli.full {
            MatchMode::FullCommand
        } else {
            MatchMode::ProcessName
        };

        let select_mode = if cli.newest {
            SelectMode::Newest
        } else if cli.oldest {
            SelectMode::Oldest
        } else {
            SelectMode::All
        };

        let filter = Self::build_filter(cli)?;
        let delimiter = cli.delimiter.clone().unwrap_or_else(|| "\n".to_string());
        let pattern = cli.pattern.clone().unwrap_or_default();

        let pidfile_options = PidFileOptions {
            pidfile: cli.pidfile.clone(),
            check_lock: cli.logpidfile,
        };

        // 验证 -L 选项必须与 -F 选项一起使用
        if pidfile_options.check_lock && pidfile_options.pidfile.is_none() {
            return Err(PgrepError::LogpidfileWithoutPidfile);
        }

        let ns_filter = Self::build_ns_filter(cli)?;

        // 验证信号选项
        let signal = if let Some(ref sig) = cli.signal {
            Some(Self::validate_signal(sig)?)
        } else {
            None
        };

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
            signal,
        })
    }

    /// 构建过滤条件
    fn build_filter(cli: &Cli) -> Result<ProcessFilter> {
        let mut filter = ProcessFilter::default();

        if let Some(ref euid_str) = cli.euid {
            filter.euids = Self::parse_uids(euid_str)?;
        }

        if let Some(ref uid_str) = cli.uid {
            filter.uids = Self::parse_uids(uid_str)?;
        }

        if let Some(ref group_str) = cli.group {
            filter.gids = Self::parse_gids(group_str)?;
        }

        if let Some(ref pgroup_str) = cli.pgroup {
            filter.pgroups = Self::parse_ids(pgroup_str)?;
        }

        if let Some(ref terminal_str) = cli.terminal {
            filter.ttys = Self::parse_ttys(terminal_str);
        }

        if let Some(ref parent_str) = cli.parent {
            filter.ppids = Self::parse_ids(parent_str)?;
        }

        if let Some(ref session_str) = cli.session {
            filter.sids = Self::parse_session_ids(session_str)?;
        }

        filter.older_than = cli.older;

        if let Some(ref runstates_str) = cli.runstates {
            filter.runstates = Self::parse_runstates(runstates_str)?;
        }

        filter.ignore_ancestors = cli.ignore_ancestors;

        Ok(filter)
    }

    /// 解析运行状态列表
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

    /// 解析用户 ID 列表（支持用户名和数字 UID）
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

    /// 解析数字 ID 列表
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

    /// 解析会话 ID 列表
    ///
    /// 特殊处理：会话 ID 0 表示当前进程的会话 ID
    fn parse_session_ids(s: &str) -> Result<Vec<i32>> {
        let mut ids = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match part.parse::<i32>() {
                Ok(0) => {
                    // 会话 ID 0 表示当前进程的会话 ID
                    let current_sid = Self::get_current_session_id();
                    ids.push(current_sid);
                }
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

    /// 获取当前进程的会话 ID
    fn get_current_session_id() -> i32 {
        unsafe { libc::getsid(0) }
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

    /// 解析组 ID 列表（支持组名和数字 GID）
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
    fn build_ns_filter(cli: &Cli) -> Result<NamespaceFilter> {
        let ns_list = if let Some(ref nslist_str) = cli.nslist {
            Self::parse_nslist(nslist_str)?
        } else if cli.ns.is_some() {
            DEFAULT_NAMESPACES.iter().map(|s| s.to_string()).collect()
        } else {
            Vec::new()
        };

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
                return Err(PgrepError::InvalidNamespace(part));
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

    /// 验证信号选项
    ///
    /// 支持信号名称（如 TERM、HUP、KILL）和信号编号（如 15、1、9）
    /// 与 procps-ng pgrep 保持一致的验证逻辑
    fn validate_signal(sig: &str) -> Result<String> {
        // 有效的信号名称列表（与 procps-ng 保持一致）
        const VALID_SIGNALS: &[&str] = &[
            "HUP",
            "INT",
            "QUIT",
            "ILL",
            "TRAP",
            "ABRT",
            "IOT",
            "BUS",
            "FPE",
            "KILL",
            "USR1",
            "SEGV",
            "USR2",
            "PIPE",
            "ALRM",
            "TERM",
            "STKFLT",
            "CHLD",
            "CONT",
            "STOP",
            "TSTP",
            "TTIN",
            "TTOU",
            "URG",
            "XCPU",
            "XFSZ",
            "VTALRM",
            "PROF",
            "WINCH",
            "IO",
            "POLL",
            "PWR",
            "SYS",
            "RTMIN",
            "RTMAX",
            // 带 SIG 前缀的版本
            "SIGHUP",
            "SIGINT",
            "SIGQUIT",
            "SIGILL",
            "SIGTRAP",
            "SIGABRT",
            "SIGIOT",
            "SIGBUS",
            "SIGFPE",
            "SIGKILL",
            "SIGUSR1",
            "SIGSEGV",
            "SIGUSR2",
            "SIGPIPE",
            "SIGALRM",
            "SIGTERM",
            "SIGSTKFLT",
            "SIGCHLD",
            "SIGCONT",
            "SIGSTOP",
            "SIGTSTP",
            "SIGTTIN",
            "SIGTTOU",
            "SIGURG",
            "SIGXCPU",
            "SIGXFSZ",
            "SIGVTALRM",
            "SIGPROF",
            "SIGWINCH",
            "SIGIO",
            "SIGPOLL",
            "SIGPWR",
            "SIGSYS",
            "SIGRTMIN",
            "SIGRTMAX",
        ];

        // 尝试解析为数字
        if let Ok(num) = sig.parse::<i32>() {
            // 负数信号无效
            if num < 0 {
                return Err(PgrepError::InvalidSignal(sig.to_string()));
            }
            // 非负数信号编号有效（与 procps-ng 保持一致，不验证上限）
            return Ok(sig.to_string());
        }

        // 检查是否是有效的信号名称（不区分大小写）
        let sig_upper = sig.to_uppercase();
        if VALID_SIGNALS
            .iter()
            .any(|s| s.eq_ignore_ascii_case(&sig_upper))
        {
            return Ok(sig.to_string());
        }

        // 无效的信号名称
        Err(PgrepError::InvalidSignal(sig.to_string()))
    }
}
