//! 运行时配置
//!
//! 定义 pkill 的运行时配置。

use crate::error::{PkillError, Result};
use crate::types::{MatchMode, ProcessFilter, SelectMode, Signal};

/// 运行时配置
///
/// 包含 pkill 运行所需的所有配置选项。
/// 可以通过 `Config::from_cli()` 从命令行参数构建。
///
/// # 需求覆盖
///
/// - 需求 1.1-1.5: 基本信号发送选项
/// - 需求 2.1-2.6: 匹配选项
/// - 需求 3.1-3.15: 过滤选项
#[derive(Debug, Clone)]
pub struct Config {
    /// 匹配模式（正则表达式）
    pub pattern: String,
    /// 匹配模式：进程名或完整命令行
    pub match_mode: MatchMode,
    /// 是否精确匹配（需求 2.2）
    pub exact: bool,
    /// 是否大小写不敏感（需求 2.5）
    pub ignore_case: bool,
    /// 选择模式：全部、最新或最旧（需求 2.3, 2.4）
    pub select_mode: SelectMode,
    /// 过滤条件（需求 3.1-3.15）
    pub filter: ProcessFilter,
    /// 要发送的信号（需求 1.2, 1.3）
    pub signal: Signal,
    /// 是否回显匹配的进程（需求 1.4）
    pub echo: bool,
    /// 是否仅计数（需求 1.5）
    pub count: bool,
    /// sigqueue 传递的值（需求 4.2）
    pub queue_value: Option<i32>,
    /// 是否要求信号处理器存在（需求 4.1）
    pub require_handler: bool,
    /// 启动时间过滤（秒）（需求 2.6）
    pub older_than: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            match_mode: MatchMode::default(),
            exact: false,
            ignore_case: false,
            select_mode: SelectMode::default(),
            filter: ProcessFilter::default(),
            signal: Signal::default(),
            echo: false,
            count: false,
            queue_value: None,
            require_handler: false,
            older_than: None,
        }
    }
}

/// 临时 CLI 结构，用于 from_cli 方法
///
/// 将在任务 7 中被正式的 Cli 结构替代。
#[derive(Debug, Default)]
pub struct Cli {
    /// 匹配模式
    pub pattern: Option<String>,
    /// 信号规范
    pub signal: Option<String>,
    /// 是否要求信号处理器
    pub require_handler: bool,
    /// sigqueue 值
    pub queue: Option<i32>,
    /// 是否回显
    pub echo: bool,
    /// 是否计数
    pub count: bool,
    /// 匹配完整命令行
    pub full: bool,
    /// 进程组过滤
    pub pgroup: Option<String>,
    /// 真实组过滤
    pub group: Option<String>,
    /// 大小写不敏感
    pub ignore_case: bool,
    /// 最新进程
    pub newest: bool,
    /// 最旧进程
    pub oldest: bool,
    /// 启动时间过滤
    pub older: Option<u64>,
    /// 父进程过滤
    pub parent: Option<String>,
    /// 会话过滤
    pub session: Option<String>,
    /// 终端过滤
    pub terminal: Option<String>,
    /// 有效用户过滤
    pub euid: Option<String>,
    /// 真实用户过滤
    pub uid: Option<String>,
    /// 精确匹配
    pub exact: bool,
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
    /// 成功时返回 `Config`，失败时返回 `PkillError`
    ///
    /// # 需求
    ///
    /// - 需求 1.1-1.5: 基本信号发送选项
    /// - 需求 2.1-2.6: 匹配选项
    /// - 需求 3.1-3.15: 过滤选项
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 解析信号（需求 1.2, 1.3）
        let signal = if let Some(ref sig_str) = cli.signal {
            Signal::parse(sig_str).ok_or(PkillError::InvalidSignal)?
        } else {
            Signal::default()
        };

        // 确定匹配模式（需求 2.1）
        let match_mode = if cli.full {
            MatchMode::FullCommand
        } else {
            MatchMode::ProcessName
        };

        // 确定选择模式（需求 2.3, 2.4）
        let select_mode = if cli.newest {
            SelectMode::Newest
        } else if cli.oldest {
            SelectMode::Oldest
        } else {
            SelectMode::All
        };

        // 构建过滤条件（需求 3.1-3.15）
        let filter = Self::build_filter(cli)?;

        // 获取模式
        let pattern = cli.pattern.clone().unwrap_or_default();

        Ok(Self {
            pattern,
            match_mode,
            exact: cli.exact,
            ignore_case: cli.ignore_case,
            select_mode,
            filter,
            signal,
            echo: cli.echo,
            count: cli.count,
            queue_value: cli.queue,
            require_handler: cli.require_handler,
            older_than: cli.older,
        })
    }

    /// 构建过滤条件
    ///
    /// 复用 pgrep 的解析逻辑。
    fn build_filter(cli: &Cli) -> Result<ProcessFilter> {
        let mut filter = ProcessFilter::default();

        // 解析有效用户（需求 3.1）
        if let Some(ref euid_str) = cli.euid {
            filter.euids = Self::parse_uids(euid_str)?;
        }

        // 解析真实用户（需求 3.2）
        if let Some(ref uid_str) = cli.uid {
            filter.uids = Self::parse_uids(uid_str)?;
        }

        // 解析进程组（需求 3.3）
        if let Some(ref pgroup_str) = cli.pgroup {
            filter.pgroups = Self::parse_ids(pgroup_str)?;
        }

        // 解析终端（需求 3.5）
        if let Some(ref terminal_str) = cli.terminal {
            filter.ttys = Self::parse_ttys(terminal_str);
        }

        // 解析父进程（需求 3.6）
        if let Some(ref parent_str) = cli.parent {
            filter.ppids = Self::parse_ids(parent_str)?;
        }

        // 解析会话（需求 3.7）
        if let Some(ref session_str) = cli.session {
            filter.sids = Self::parse_ids(session_str)?;
        }

        Ok(filter)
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

    /// 解析 ID 列表（进程组、父进程、会话）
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
        assert!(matches!(result.unwrap_err(), PkillError::InvalidSignal));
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
            queue: Some(42),
            ..Default::default()
        };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.queue_value, Some(42));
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
}
