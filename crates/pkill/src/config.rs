//! 运行时配置
//!
//! 定义 pkill 的运行时配置。
//!
//! # 概述
//!
//! 本模块提供 [`Config`] 结构体，用于存储 pkill 命令的运行时配置。
//! 配置可以通过 [`Config::from_cli()`] 方法从命令行参数构建。
//!
//! # 示例
//!
//! ```rust
//! use pkill::config::Config;
//! use pkill::cli::Cli;
//!
//! // 从默认 Cli 构建配置
//! let cli = Cli::default();
//! let config = Config::from_cli(&cli).unwrap();
//!
//! // 检查默认值
//! assert_eq!(config.signal.number, 15); // SIGTERM
//! assert!(!config.echo);
//! assert!(!config.count);
//! ```

use crate::cli::Cli;
use crate::error::{PkillError, Result};
use crate::types::{MatchMode, ProcessFilter, SelectMode, Signal};
use pgrep::types::{NamespaceFilter, PidFileOptions, DEFAULT_NAMESPACES, VALID_NAMESPACES};

/// 运行时配置
///
/// 包含 pkill 运行所需的所有配置选项。
/// 可以通过 [`Config::from_cli()`] 从命令行参数构建。
///
/// # 字段说明
///
/// ## 匹配选项
///
/// - `pattern`: 用于匹配进程的正则表达式模式
/// - `match_mode`: 匹配模式（进程名或完整命令行）
/// - `exact`: 是否精确匹配（非正则表达式）
/// - `ignore_case`: 是否大小写不敏感
///
/// ## 选择选项
///
/// - `select_mode`: 选择模式（全部、最新或最旧）
/// - `older_than`: 启动时间过滤（秒）
///
/// ## 过滤选项
///
/// - `filter`: 进程过滤条件（UID、GID、终端等）
/// - `pidfile_options`: PID 文件选项
/// - `ns_filter`: 命名空间过滤条件
///
/// ## 信号选项
///
/// - `signal`: 要发送的信号
/// - `queue_value`: sigqueue 传递的值
/// - `require_handler`: 是否要求信号处理器存在
///
/// ## 输出选项
///
/// - `echo`: 是否回显匹配的进程
/// - `count`: 是否仅计数
///
/// # 示例
///
/// ```rust
/// use pkill::config::Config;
/// use pkill::types::{Signal, MatchMode, SelectMode};
///
/// let config = Config::default();
/// assert_eq!(config.signal.number, 15);
/// assert_eq!(config.match_mode, MatchMode::ProcessName);
/// assert_eq!(config.select_mode, SelectMode::All);
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 匹配模式（正则表达式）
    ///
    /// 用于匹配进程名或命令行的模式字符串。
    /// 默认为空字符串。
    pub pattern: String,

    /// 匹配模式：进程名或完整命令行
    ///
    /// - `ProcessName`: 仅匹配进程名（comm）
    /// - `FullCommand`: 匹配完整命令行（-f 选项）
    pub match_mode: MatchMode,

    /// 是否精确匹配
    ///
    /// 启用后，模式必须完全匹配进程名，而非正则表达式匹配。
    /// 对应 -x/--exact 选项。
    pub exact: bool,

    /// 是否大小写不敏感
    ///
    /// 启用后，匹配时忽略大小写。
    /// 对应 -i/--ignore-case 选项。
    pub ignore_case: bool,

    /// 选择模式：全部、最新或最旧
    ///
    /// - `All`: 选择所有匹配进程
    /// - `Newest`: 仅选择最新启动的进程（-n 选项）
    /// - `Oldest`: 仅选择最早启动的进程（-o 选项）
    pub select_mode: SelectMode,

    /// 过滤条件
    ///
    /// 包含 UID、GID、终端、父进程等过滤条件。
    /// 多个条件之间为 AND 逻辑。
    pub filter: ProcessFilter,

    /// PID 文件选项
    ///
    /// 用于从 PID 文件读取进程 ID。
    /// 对应 -F/--pidfile 和 -L/--logpidfile 选项。
    pub pidfile_options: PidFileOptions,

    /// 命名空间过滤条件
    ///
    /// 用于按命名空间和 cgroup 过滤进程。
    /// 对应 --ns、--nslist 和 --cgroup 选项。
    pub ns_filter: NamespaceFilter,

    /// 要发送的信号
    ///
    /// 默认为 SIGTERM（15）。
    pub signal: Signal,

    /// 是否回显匹配的进程
    ///
    /// 启用后，显示被信号影响的进程名和 PID。
    /// 对应 -e/--echo 选项。
    pub echo: bool,

    /// 是否仅计数
    ///
    /// 启用后，仅输出匹配进程的数量，不发送信号。
    /// 对应 -c/--count 选项。
    pub count: bool,

    /// sigqueue 传递的值
    ///
    /// 使用 sigqueue 发送信号时传递的整数值。
    /// 对应 -q/--queue 选项。
    pub queue_value: Option<i32>,

    /// 是否要求信号处理器存在
    ///
    /// 启用后，仅向有信号处理器的进程发送信号。
    /// 对应 -H/--require-handler 选项。
    pub require_handler: bool,

    /// 启动时间过滤（秒）
    ///
    /// 仅选择启动超过指定秒数的进程。
    /// 对应 -O/--older 选项。
    pub older_than: Option<u64>,
}

impl Default for Config {
    /// 返回默认配置
    ///
    /// 默认值：
    /// - `pattern`: 空字符串
    /// - `match_mode`: `ProcessName`
    /// - `exact`: `false`
    /// - `ignore_case`: `false`
    /// - `select_mode`: `All`
    /// - `filter`: 空过滤条件
    /// - `pidfile_options`: 默认值
    /// - `ns_filter`: 默认值
    /// - `signal`: SIGTERM（15）
    /// - `echo`: `false`
    /// - `count`: `false`
    /// - `queue_value`: `None`
    /// - `require_handler`: `false`
    /// - `older_than`: `None`
    fn default() -> Self {
        Self {
            pattern: String::new(),
            match_mode: MatchMode::default(),
            exact: false,
            ignore_case: false,
            select_mode: SelectMode::default(),
            filter: ProcessFilter::default(),
            pidfile_options: PidFileOptions::default(),
            ns_filter: NamespaceFilter::default(),
            signal: Signal::default(),
            echo: false,
            count: false,
            queue_value: None,
            require_handler: false,
            older_than: None,
        }
    }
}

impl Config {
    /// 转换为 pgrep 配置
    ///
    /// 用于复用 pgrep 的 ProcessMatcher 和 ProcessCollector。
    ///
    /// # 返回
    ///
    /// pgrep 的运行时配置
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::config::Config;
    ///
    /// let config = Config::default();
    /// let pgrep_config = config.to_pgrep_config();
    /// assert_eq!(pgrep_config.pattern, "");
    /// ```
    pub fn to_pgrep_config(&self) -> pgrep::config::Config {
        pgrep::config::Config {
            pattern: self.pattern.clone(),
            match_mode: self.match_mode,
            exact: self.exact,
            ignore_case: self.ignore_case,
            output_format: pgrep::types::OutputFormat::PidOnly,
            select_mode: pgrep::types::SelectMode::All, // 选择在 pkill 中处理
            filter: self.filter.clone(),
            delimiter: "\n".to_string(),
            invert: false,
            lightweight: false,
            pidfile_options: self.pidfile_options.clone(),
            ns_filter: self.ns_filter.clone(),
            signal: None,
        }
    }

    /// 从命令行参数构建配置
    ///
    /// 解析命令行参数并构建运行时配置。
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回
    ///
    /// 成功时返回 `Config`，失败时返回 `PkillError`
    ///
    /// # 错误
    ///
    /// - `PkillError::InvalidSignal` - 无效的信号规范
    /// - `PkillError::InvalidUser` - 无效的用户名
    /// - `PkillError::InvalidGroup` - 无效的组名
    /// - `PkillError::InvalidArgument` - 无效的参数
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::config::Config;
    /// use pkill::cli::Cli;
    ///
    /// let cli = Cli {
    ///     pattern: Some("bash".to_string()),
    ///     signal: Some("KILL".to_string()),
    ///     ..Default::default()
    /// };
    /// let config = Config::from_cli(&cli).unwrap();
    /// assert_eq!(config.pattern, "bash");
    /// assert_eq!(config.signal.number, 9);
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 检查互斥选项：-n 和 -o 不能同时使用
        if cli.newest && cli.oldest {
            // 与系统 pkill 一致：先输出空行，再打印帮助信息到 stderr
            eprintln!();
            crate::cli::print_help_stderr();
            return Err(PkillError::MutuallyExclusiveOptions);
        }

        // 解析信号
        let signal = if let Some(ref sig_str) = cli.signal {
            Signal::parse(sig_str).ok_or_else(|| PkillError::InvalidSignal(sig_str.clone()))?
        } else {
            Signal::default()
        };

        // 确定匹配模式
        let match_mode = if cli.full {
            MatchMode::FullCommand
        } else {
            MatchMode::ProcessName
        };

        // 确定选择模式
        let select_mode = if cli.newest {
            SelectMode::Newest
        } else if cli.oldest {
            SelectMode::Oldest
        } else {
            SelectMode::All
        };

        // 构建过滤条件
        let filter = Self::build_filter(cli)?;

        // 构建 PID 文件选项
        let pidfile_options = PidFileOptions {
            pidfile: cli.pidfile.clone(),
            check_lock: cli.logpidfile,
        };

        // 验证 -L 选项必须与 -F 选项一起使用
        if pidfile_options.check_lock && pidfile_options.pidfile.is_none() {
            return Err(PkillError::InvalidArgument(
                "-L without -F makes no sense".to_string(),
            ));
        }

        // 构建命名空间过滤条件
        let ns_filter = Self::build_ns_filter(cli)?;

        // 获取模式
        let pattern = cli.pattern.clone().unwrap_or_default();

        Ok(Self {
            pattern,
            match_mode,
            exact: cli.exact,
            ignore_case: cli.ignore_case,
            select_mode,
            filter,
            pidfile_options,
            ns_filter,
            signal,
            echo: cli.echo,
            count: cli.count,
            queue_value: Self::parse_queue_value(&cli.queue),
            require_handler: cli.require_handler,
            older_than: cli.older,
        })
    }

    /// 解析 queue 值
    ///
    /// 与原生 pkill 兼容：无效数字被解释为 0。
    ///
    /// # 参数
    ///
    /// * `queue` - 可选的 queue 字符串值
    ///
    /// # 返回
    ///
    /// 解析后的整数值，无效数字返回 0
    fn parse_queue_value(queue: &Option<String>) -> Option<i32> {
        queue.as_ref().map(|s| s.parse::<i32>().unwrap_or(0))
    }

    /// 构建过滤条件
    ///
    /// 从命令行参数构建进程过滤条件。
    ///
    /// # 参数
    ///
    /// * `cli` - 命令行参数
    ///
    /// # 返回
    ///
    /// 成功时返回 `ProcessFilter`，失败时返回错误
    fn build_filter(cli: &Cli) -> Result<ProcessFilter> {
        let mut filter = ProcessFilter::default();

        // 解析有效用户
        if let Some(ref euid_str) = cli.euid {
            filter.euids = Self::parse_uids(euid_str)?;
        }

        // 解析真实用户
        if let Some(ref uid_str) = cli.uid {
            filter.uids = Self::parse_uids(uid_str)?;
        }

        // 解析真实组
        if let Some(ref group_str) = cli.group {
            filter.gids = Self::parse_gids(group_str)?;
        }

        // 解析进程组
        if let Some(ref pgroup_str) = cli.pgroup {
            filter.pgroups = Self::parse_ids(pgroup_str)?;
        }

        // 解析终端
        if let Some(ref terminal_str) = cli.terminal {
            filter.ttys = Self::parse_ttys(terminal_str);
        }

        // 解析父进程
        if let Some(ref parent_str) = cli.parent {
            filter.ppids = Self::parse_ids(parent_str)?;
        }

        // 解析会话
        if let Some(ref session_str) = cli.session {
            filter.sids = Self::parse_session_ids(session_str)?;
        }

        // 解析启动时间过滤
        filter.older_than = cli.older;

        // 解析运行状态
        if let Some(ref runstates_str) = cli.runstates {
            filter.runstates = Self::parse_runstates(runstates_str)?;
        }

        // 设置排除祖先进程
        filter.ignore_ancestors = cli.ignore_ancestors;

        Ok(filter)
    }

    /// 构建命名空间过滤条件
    ///
    /// # 参数
    ///
    /// * `cli` - 命令行参数
    ///
    /// # 返回
    ///
    /// 成功时返回 `NamespaceFilter`，失败时返回错误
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

    /// 解析用户 ID 列表
    ///
    /// 支持用户名和数字 UID，以逗号分隔。
    ///
    /// # 参数
    ///
    /// * `s` - 用户 ID 字符串（如 "1000,1001" 或 "root,user"）
    ///
    /// # 返回
    ///
    /// 成功时返回 UID 列表，失败时返回错误
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let uids = Config::parse_uids("1000,root").unwrap();
    /// assert_eq!(uids, vec![1000, 0]);
    /// ```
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
                    return Err(PkillError::InvalidUser(part.to_string()));
                }
            }
        }
        Ok(uids)
    }

    /// 解析组 ID 列表
    ///
    /// 支持组名和数字 GID，以逗号分隔。
    ///
    /// # 参数
    ///
    /// * `s` - 组 ID 字符串（如 "100,200" 或 "root,users"）
    ///
    /// # 返回
    ///
    /// 成功时返回 GID 列表，失败时返回错误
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
                    return Err(PkillError::InvalidGroup(part.to_string()));
                }
            }
        }
        Ok(gids)
    }

    /// 解析 ID 列表（进程组、父进程）
    ///
    /// # 参数
    ///
    /// * `s` - ID 字符串（如 "1,2,3"）
    ///
    /// # 返回
    ///
    /// 成功时返回 ID 列表，失败时返回错误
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
                    return Err(PkillError::InvalidArgument(format!(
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
    /// 特殊处理：会话 ID 0 表示当前进程的会话 ID。
    ///
    /// # 参数
    ///
    /// * `s` - 会话 ID 字符串（如 "0,1000"）
    ///
    /// # 返回
    ///
    /// 成功时返回会话 ID 列表，失败时返回错误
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
                    return Err(PkillError::InvalidArgument(format!(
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
    ///
    /// # 参数
    ///
    /// * `s` - 终端字符串（如 "pts/0,tty1"）
    ///
    /// # 返回
    ///
    /// 终端名称列表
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

    /// 解析运行状态列表
    ///
    /// 有效状态码：D, I, R, S, T, t, W, X, Z
    ///
    /// # 参数
    ///
    /// * `s` - 运行状态字符串（如 "R,S,D"）
    ///
    /// # 返回
    ///
    /// 成功时返回状态列表，失败时返回错误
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
                return Err(PkillError::InvalidArgument(format!(
                    "invalid runstate: {}",
                    c
                )));
            }
        }

        Ok(states)
    }

    /// 解析命名空间类型列表
    ///
    /// 有效值：ipc, mnt, net, pid, user, uts
    ///
    /// # 参数
    ///
    /// * `s` - 命名空间类型字符串（如 "net,pid"）
    ///
    /// # 返回
    ///
    /// 成功时返回命名空间类型列表，失败时返回错误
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
                return Err(PkillError::InvalidArgument(format!(
                    "invalid namespace: {}",
                    part
                )));
            }
        }
        Ok(ns_list)
    }

    /// 解析 cgroup 名称列表
    ///
    /// # 参数
    ///
    /// * `s` - cgroup 名称字符串（如 "/user.slice,/system.slice"）
    ///
    /// # 返回
    ///
    /// cgroup 名称列表
    fn parse_cgroups(s: &str) -> Vec<String> {
        s.split(',')
            .map(|part| part.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// 查找用户名对应的 UID
    ///
    /// # 参数
    ///
    /// * `name` - 用户名
    ///
    /// # 返回
    ///
    /// 找到时返回 UID，否则返回 None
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

    /// 查找组名对应的 GID
    ///
    /// # 参数
    ///
    /// * `name` - 组名
    ///
    /// # 返回
    ///
    /// 找到时返回 GID，否则返回 None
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
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== Config 默认值测试 ====================

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.pattern, "");
        assert_eq!(config.match_mode, MatchMode::ProcessName);
        assert!(!config.exact);
        assert!(!config.ignore_case);
        assert_eq!(config.select_mode, SelectMode::All);
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
        assert!(!config.echo);
        assert!(!config.count);
        assert!(config.queue_value.is_none());
        assert!(!config.require_handler);
        assert!(config.older_than.is_none());
    }

    #[test]
    fn test_config_default_filter() {
        let config = Config::default();
        assert!(config.filter.euids.is_empty());
        assert!(config.filter.uids.is_empty());
        assert!(config.filter.pgroups.is_empty());
        assert!(config.filter.ttys.is_empty());
        assert!(config.filter.ppids.is_empty());
        assert!(config.filter.sids.is_empty());
    }

    // ==================== from_cli 基本测试 ====================

    #[test]
    fn test_from_cli_default() {
        let cli = Cli::default();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pattern, "");
        assert_eq!(config.signal.number, 15);
    }

    #[test]
    fn test_from_cli_with_pattern() {
        let cli = Cli {
            pattern: Some("bash".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pattern, "bash");
    }

    // ==================== 信号解析测试 ====================

    #[test]
    fn test_from_cli_signal_name() {
        let cli = Cli {
            signal: Some("KILL".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_from_cli_signal_number() {
        let cli = Cli {
            signal: Some("9".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_from_cli_signal_sigterm() {
        let cli = Cli {
            signal: Some("SIGTERM".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.signal.number, 15);
    }

    #[test]
    fn test_from_cli_signal_invalid() {
        let cli = Cli {
            signal: Some("INVALID".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PkillError::InvalidSignal(_)));
    }

    // ==================== 匹配模式测试 ====================

    #[test]
    fn test_from_cli_full_command() {
        let cli = Cli {
            full: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_from_cli_process_name() {
        let cli = Cli {
            full: false,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.match_mode, MatchMode::ProcessName);
    }

    #[test]
    fn test_from_cli_exact() {
        let cli = Cli {
            exact: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.exact);
    }

    #[test]
    fn test_from_cli_ignore_case() {
        let cli = Cli {
            ignore_case: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.ignore_case);
    }

    // ==================== 选择模式测试 ====================

    #[test]
    fn test_from_cli_newest() {
        let cli = Cli {
            newest: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_from_cli_oldest() {
        let cli = Cli {
            oldest: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_from_cli_select_all() {
        let cli = Cli::default();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.select_mode, SelectMode::All);
    }

    // ==================== 信号选项测试 ====================

    #[test]
    fn test_from_cli_echo() {
        let cli = Cli {
            echo: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.echo);
    }

    #[test]
    fn test_from_cli_count() {
        let cli = Cli {
            count: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.count);
    }

    #[test]
    fn test_from_cli_queue_value() {
        let cli = Cli {
            queue: Some("42".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.queue_value, Some(42));
    }

    #[test]
    fn test_from_cli_queue_value_invalid() {
        // 与原生 pkill 兼容：无效数字被解释为 0
        let cli = Cli {
            queue: Some("abc".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.queue_value, Some(0));
    }

    #[test]
    fn test_from_cli_require_handler() {
        let cli = Cli {
            require_handler: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.require_handler);
    }

    #[test]
    fn test_from_cli_older_than() {
        let cli = Cli {
            older: Some(60),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.older_than, Some(60));
    }

    // ==================== 过滤条件测试 ====================

    #[test]
    fn test_from_cli_euid_single() {
        let cli = Cli {
            euid: Some("1000".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_from_cli_euid_multiple() {
        let cli = Cli {
            euid: Some("1000,1001".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.euids, vec![1000, 1001]);
    }

    #[test]
    fn test_from_cli_uid_single() {
        let cli = Cli {
            uid: Some("0".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_from_cli_pgroup() {
        let cli = Cli {
            pgroup: Some("100,200".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.pgroups, vec![100, 200]);
    }

    #[test]
    fn test_from_cli_terminal() {
        let cli = Cli {
            terminal: Some("pts/0,tty1".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.ttys, vec!["pts/0", "tty1"]);
    }

    #[test]
    fn test_from_cli_terminal_with_dev_prefix() {
        let cli = Cli {
            terminal: Some("/dev/pts/0".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.ttys, vec!["pts/0"]);
    }

    #[test]
    fn test_from_cli_parent() {
        let cli = Cli {
            parent: Some("1,2".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.ppids, vec![1, 2]);
    }

    #[test]
    fn test_from_cli_session() {
        let cli = Cli {
            session: Some("1000".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.sids, vec![1000]);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_from_cli_invalid_user() {
        let cli = Cli {
            euid: Some("nonexistent_user_xyz".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_cli_invalid_pgroup() {
        let cli = Cli {
            pgroup: Some("abc".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_cli_invalid_ppid() {
        let cli = Cli {
            parent: Some("not_a_number".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_from_cli_combined_options() {
        let cli = Cli {
            pattern: Some("bash".to_string()),
            signal: Some("9".to_string()),
            full: true,
            exact: true,
            ignore_case: true,
            newest: true,
            echo: true,
            euid: Some("1000".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pattern, "bash");
        assert_eq!(config.signal.number, 9);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
        assert!(config.exact);
        assert!(config.ignore_case);
        assert_eq!(config.select_mode, SelectMode::Newest);
        assert!(config.echo);
        assert_eq!(config.filter.euids, vec![1000]);
    }

    // ==================== 辅助函数测试 ====================

    #[test]
    fn test_parse_uids_single() {
        let result = Config::parse_uids("1000").unwrap();
        assert_eq!(result, vec![1000]);
    }

    #[test]
    fn test_parse_uids_multiple() {
        let result = Config::parse_uids("1000,1001,1002").unwrap();
        assert_eq!(result, vec![1000, 1001, 1002]);
    }

    #[test]
    fn test_parse_uids_with_spaces() {
        let result = Config::parse_uids("1000, 1001, 1002").unwrap();
        assert_eq!(result, vec![1000, 1001, 1002]);
    }

    #[test]
    fn test_parse_uids_empty_parts() {
        let result = Config::parse_uids("1000,,1001").unwrap();
        assert_eq!(result, vec![1000, 1001]);
    }

    #[test]
    fn test_parse_uids_root_user() {
        // root 用户应该存在于所有 Linux 系统
        let result = Config::parse_uids("root").unwrap();
        assert_eq!(result, vec![0]);
    }

    #[test]
    fn test_parse_ids_single() {
        let result = Config::parse_ids("100").unwrap();
        assert_eq!(result, vec![100]);
    }

    #[test]
    fn test_parse_ids_multiple() {
        let result = Config::parse_ids("1,2,3").unwrap();
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_parse_ids_negative() {
        let result = Config::parse_ids("-1").unwrap();
        assert_eq!(result, vec![-1]);
    }

    #[test]
    fn test_parse_ids_invalid() {
        let result = Config::parse_ids("abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_ttys_single() {
        let result = Config::parse_ttys("pts/0");
        assert_eq!(result, vec!["pts/0"]);
    }

    #[test]
    fn test_parse_ttys_multiple() {
        let result = Config::parse_ttys("pts/0,tty1,pts/1");
        assert_eq!(result, vec!["pts/0", "tty1", "pts/1"]);
    }

    #[test]
    fn test_parse_ttys_strip_dev() {
        let result = Config::parse_ttys("/dev/pts/0,/dev/tty1");
        assert_eq!(result, vec!["pts/0", "tty1"]);
    }

    #[test]
    fn test_parse_ttys_empty() {
        let result = Config::parse_ttys("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_lookup_user_root() {
        let uid = Config::lookup_user("root");
        assert_eq!(uid, Some(0));
    }

    #[test]
    fn test_lookup_user_nonexistent() {
        let uid = Config::lookup_user("nonexistent_user_xyz_12345");
        assert!(uid.is_none());
    }

    // ==================== 新增测试：gids、runstates、ns_filter 等 ====================

    #[test]
    fn test_config_default_gids() {
        let config = Config::default();
        assert!(config.filter.gids.is_empty());
    }

    #[test]
    fn test_config_default_runstates() {
        let config = Config::default();
        assert!(config.filter.runstates.is_empty());
    }

    #[test]
    fn test_config_default_ignore_ancestors() {
        let config = Config::default();
        assert!(!config.filter.ignore_ancestors);
    }

    #[test]
    fn test_config_default_pidfile_options() {
        let config = Config::default();
        assert!(config.pidfile_options.pidfile.is_none());
        assert!(!config.pidfile_options.check_lock);
    }

    #[test]
    fn test_config_default_ns_filter() {
        let config = Config::default();
        assert!(config.ns_filter.ns_pid.is_none());
        assert!(config.ns_filter.ns_list.is_empty());
        assert!(config.ns_filter.cgroups.is_empty());
    }

    #[test]
    fn test_from_cli_group_single() {
        let cli = Cli {
            group: Some("0".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.gids, vec![0]);
    }

    #[test]
    fn test_from_cli_group_multiple() {
        let cli = Cli {
            group: Some("100,200".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.gids, vec![100, 200]);
    }

    #[test]
    fn test_from_cli_session_zero() {
        // 会话 ID 0 应该被替换为当前进程的会话 ID
        let cli = Cli {
            session: Some("0".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        let current_sid = unsafe { libc::getsid(0) };
        assert_eq!(config.filter.sids, vec![current_sid]);
    }

    #[test]
    fn test_from_cli_runstates() {
        let cli = Cli {
            runstates: Some("R,S".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.runstates, vec!['R', 'S']);
    }

    #[test]
    fn test_from_cli_runstates_no_comma() {
        let cli = Cli {
            runstates: Some("RS".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.filter.runstates, vec!['R', 'S']);
    }

    #[test]
    fn test_from_cli_runstates_invalid() {
        let cli = Cli {
            runstates: Some("X,Y".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_cli_ignore_ancestors() {
        let cli = Cli {
            ignore_ancestors: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.filter.ignore_ancestors);
    }

    #[test]
    fn test_from_cli_pidfile() {
        let cli = Cli {
            pidfile: Some("/var/run/test.pid".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(
            config.pidfile_options.pidfile,
            Some("/var/run/test.pid".to_string())
        );
    }

    #[test]
    fn test_from_cli_pidfile_with_logpidfile() {
        let cli = Cli {
            pidfile: Some("/var/run/test.pid".to_string()),
            logpidfile: true,
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.pidfile_options.check_lock);
    }

    #[test]
    fn test_from_cli_logpidfile_without_pidfile() {
        let cli = Cli {
            logpidfile: true,
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_cli_ns() {
        let cli = Cli {
            ns: Some(1),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.ns_filter.ns_pid, Some(1));
        // 默认应该包含所有命名空间类型
        assert_eq!(config.ns_filter.ns_list.len(), 6);
    }

    #[test]
    fn test_from_cli_nslist() {
        let cli = Cli {
            ns: Some(1),
            nslist: Some("net,pid".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.ns_filter.ns_list, vec!["net", "pid"]);
    }

    #[test]
    fn test_from_cli_nslist_invalid() {
        let cli = Cli {
            nslist: Some("invalid".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_cli_cgroup() {
        let cli = Cli {
            cgroup: Some("/user.slice,/system.slice".to_string()),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(
            config.ns_filter.cgroups,
            vec!["/user.slice", "/system.slice"]
        );
    }

    #[test]
    fn test_from_cli_invalid_group() {
        let cli = Cli {
            group: Some("nonexistent_group_xyz".to_string()),
            ..Default::default()
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }

    // ==================== 辅助函数测试 ====================

    #[test]
    fn test_parse_gids_single() {
        let result = Config::parse_gids("100").unwrap();
        assert_eq!(result, vec![100]);
    }

    #[test]
    fn test_parse_gids_multiple() {
        let result = Config::parse_gids("100,200,300").unwrap();
        assert_eq!(result, vec![100, 200, 300]);
    }

    #[test]
    fn test_parse_gids_root_group() {
        // root 组应该存在于所有 Linux 系统
        let result = Config::parse_gids("root").unwrap();
        assert_eq!(result, vec![0]);
    }

    #[test]
    fn test_parse_session_ids_single() {
        let result = Config::parse_session_ids("1000").unwrap();
        assert_eq!(result, vec![1000]);
    }

    #[test]
    fn test_parse_session_ids_zero() {
        let result = Config::parse_session_ids("0").unwrap();
        let current_sid = unsafe { libc::getsid(0) };
        assert_eq!(result, vec![current_sid]);
    }

    #[test]
    fn test_parse_runstates_valid() {
        let result = Config::parse_runstates("R,S,D").unwrap();
        assert_eq!(result, vec!['R', 'S', 'D']);
    }

    #[test]
    fn test_parse_runstates_no_comma() {
        let result = Config::parse_runstates("RSD").unwrap();
        assert_eq!(result, vec!['R', 'S', 'D']);
    }

    #[test]
    fn test_parse_runstates_all_valid() {
        let result = Config::parse_runstates("DIRSTtWXZ").unwrap();
        assert_eq!(result.len(), 9);
    }

    #[test]
    fn test_parse_runstates_invalid() {
        let result = Config::parse_runstates("A");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_runstates_dedup() {
        let result = Config::parse_runstates("R,R,S,S").unwrap();
        assert_eq!(result, vec!['R', 'S']);
    }

    #[test]
    fn test_parse_nslist_valid() {
        let result = Config::parse_nslist("net,pid,user").unwrap();
        assert_eq!(result, vec!["net", "pid", "user"]);
    }

    #[test]
    fn test_parse_nslist_case_insensitive() {
        let result = Config::parse_nslist("NET,PID").unwrap();
        assert_eq!(result, vec!["net", "pid"]);
    }

    #[test]
    fn test_parse_nslist_invalid() {
        let result = Config::parse_nslist("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_nslist_dedup() {
        let result = Config::parse_nslist("net,net,pid").unwrap();
        assert_eq!(result, vec!["net", "pid"]);
    }

    #[test]
    fn test_parse_cgroups_single() {
        let result = Config::parse_cgroups("/user.slice");
        assert_eq!(result, vec!["/user.slice"]);
    }

    #[test]
    fn test_parse_cgroups_multiple() {
        let result = Config::parse_cgroups("/user.slice,/system.slice");
        assert_eq!(result, vec!["/user.slice", "/system.slice"]);
    }

    #[test]
    fn test_parse_cgroups_empty() {
        let result = Config::parse_cgroups("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_lookup_group_root() {
        let gid = Config::lookup_group("root");
        assert_eq!(gid, Some(0));
    }

    #[test]
    fn test_lookup_group_nonexistent() {
        let gid = Config::lookup_group("nonexistent_group_xyz_12345");
        assert!(gid.is_none());
    }

    // ==================== to_pgrep_config 测试 ====================

    #[test]
    fn test_to_pgrep_config_basic() {
        let config = Config {
            pattern: "bash".to_string(),
            match_mode: MatchMode::FullCommand,
            exact: true,
            ignore_case: true,
            ..Default::default()
        };
        let pgrep_config = config.to_pgrep_config();
        assert_eq!(pgrep_config.pattern, "bash");
        assert_eq!(pgrep_config.match_mode, MatchMode::FullCommand);
        assert!(pgrep_config.exact);
        assert!(pgrep_config.ignore_case);
    }

    #[test]
    fn test_to_pgrep_config_filter() {
        let mut filter = ProcessFilter::default();
        filter.euids = vec![1000];
        filter.ppids = vec![1];

        let config = Config {
            filter,
            ..Default::default()
        };
        let pgrep_config = config.to_pgrep_config();
        assert_eq!(pgrep_config.filter.euids, vec![1000]);
        assert_eq!(pgrep_config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_to_pgrep_config_pidfile_options() {
        let config = Config {
            pidfile_options: PidFileOptions {
                pidfile: Some("/var/run/test.pid".to_string()),
                check_lock: true,
            },
            ..Default::default()
        };
        let pgrep_config = config.to_pgrep_config();
        assert_eq!(
            pgrep_config.pidfile_options.pidfile,
            Some("/var/run/test.pid".to_string())
        );
        assert!(pgrep_config.pidfile_options.check_lock);
    }

    #[test]
    fn test_to_pgrep_config_ns_filter() {
        let config = Config {
            ns_filter: NamespaceFilter {
                ns_pid: Some(1),
                ns_list: vec!["net".to_string(), "pid".to_string()],
                cgroups: vec!["/user.slice".to_string()],
            },
            ..Default::default()
        };
        let pgrep_config = config.to_pgrep_config();
        assert_eq!(pgrep_config.ns_filter.ns_pid, Some(1));
        assert_eq!(pgrep_config.ns_filter.ns_list, vec!["net", "pid"]);
        assert_eq!(pgrep_config.ns_filter.cgroups, vec!["/user.slice"]);
    }
}
