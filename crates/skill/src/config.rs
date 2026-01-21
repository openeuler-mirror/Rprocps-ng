//! 运行时配置
//!
//! 定义 skill 命令的运行时配置。

use crate::error::SkillError;
use crate::types::{SelectCriteria, Signal};

/// 运行时配置
///
/// 包含 skill 命令执行所需的所有配置信息。
///
/// # 字段
///
/// * `criteria` - 进程选择条件（用户、终端、命令、PID）
/// * `signal` - 要发送的信号，默认为 SIGTERM
/// * `verbose` - 是否启用详细输出模式
/// * `interactive` - 是否启用交互确认模式
/// * `no_action` - 是否仅模拟，不实际发送信号
///
/// # 示例
///
/// ```
/// use skill::config::Config;
/// use skill::types::{SelectCriteria, Signal};
///
/// let mut criteria = SelectCriteria::new();
/// criteria.users.push("root".to_string());
///
/// let config = Config {
///     criteria,
///     signal: Signal::default(),
///     verbose: false,
///     interactive: false,
///     no_action: false,
///     used_options: false,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 选择条件
    pub criteria: SelectCriteria,
    /// 要发送的信号
    pub signal: Signal,
    /// 是否详细输出
    pub verbose: bool,
    /// 是否交互确认
    pub interactive: bool,
    /// 是否仅模拟，不实际发送信号
    pub no_action: bool,
    /// 是否使用了选项（而不是位置参数）
    /// 这影响 no_action 模式下的输出行为
    pub used_options: bool,
}

impl Config {
    /// 创建新的配置
    ///
    /// # 参数
    ///
    /// * `criteria` - 进程选择条件
    /// * `signal` - 要发送的信号
    /// * `verbose` - 是否详细输出
    /// * `interactive` - 是否交互确认
    /// * `no_action` - 是否仅模拟，不实际发送信号
    pub fn new(
        criteria: SelectCriteria,
        signal: Signal,
        verbose: bool,
        interactive: bool,
        no_action: bool,
    ) -> Self {
        Self {
            criteria,
            signal,
            verbose,
            interactive,
            no_action,
            used_options: false,
        }
    }

    /// 创建默认配置
    ///
    /// 使用空的选择条件和默认信号（SIGTERM）。
    pub fn default_config() -> Self {
        Self {
            criteria: SelectCriteria::new(),
            signal: Signal::default(),
            verbose: false,
            interactive: false,
            no_action: false,
            used_options: false,
        }
    }

    /// 从 CLI 参数构建配置
    ///
    /// # 参数
    ///
    /// * `signal_spec` - 信号规范（可选）
    /// * `users` - 用户列表
    /// * `ttys` - 终端列表
    /// * `commands` - 命令列表
    /// * `pids` - PID 列表
    /// * `verbose` - 是否详细输出
    /// * `interactive` - 是否交互确认
    /// * `no_action` - 是否仅模拟，不实际发送信号
    ///
    /// # 返回值
    ///
    /// * `Ok(Config)` - 成功构建配置
    /// * `Err(SkillError)` - 无效的信号规范
    #[allow(clippy::too_many_arguments)]
    pub fn from_cli(
        signal_spec: Option<&str>,
        users: Vec<String>,
        ttys: Vec<String>,
        commands: Vec<String>,
        pids: Vec<i32>,
        verbose: bool,
        interactive: bool,
        no_action: bool,
        used_options: bool,
    ) -> Result<Self, SkillError> {
        // 解析信号
        let signal = match signal_spec {
            Some(spec) => Signal::parse(spec).ok_or(SkillError::InvalidSignal)?,
            None => Signal::default(),
        };

        // 构建选择条件
        let criteria = SelectCriteria {
            users,
            ttys,
            commands,
            pids,
        };

        Ok(Self {
            criteria,
            signal,
            verbose,
            interactive,
            no_action,
            used_options,
        })
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let mut criteria = SelectCriteria::new();
        criteria.users.push("root".to_string());

        let config = Config::new(
            criteria.clone(),
            Signal::from_number(9).unwrap(),
            true,
            false,
            false,
        );

        assert_eq!(config.criteria.users, vec!["root".to_string()]);
        assert_eq!(config.signal.number, 9);
        assert!(config.verbose);
        assert!(!config.interactive);
        assert!(!config.no_action);
    }

    #[test]
    fn test_default_config() {
        let config = Config::default_config();

        assert!(config.criteria.is_empty());
        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
        assert!(!config.verbose);
        assert!(!config.interactive);
        assert!(!config.no_action);
    }

    #[test]
    fn test_default_trait() {
        let config = Config::default();

        assert!(config.criteria.is_empty());
        assert_eq!(config.signal.number, 15);
        assert!(!config.verbose);
        assert!(!config.interactive);
        assert!(!config.no_action);
    }

    #[test]
    fn test_from_cli_with_signal_name() {
        let config = Config::from_cli(
            Some("KILL"),
            vec!["root".to_string()],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
        assert_eq!(config.criteria.users, vec!["root".to_string()]);
    }

    #[test]
    fn test_from_cli_with_signal_number() {
        let config = Config::from_cli(
            Some("15"),
            vec![],
            vec!["pts/0".to_string()],
            vec![],
            vec![],
            true,
            false,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
        assert_eq!(config.criteria.ttys, vec!["pts/0".to_string()]);
        assert!(config.verbose);
    }

    #[test]
    fn test_from_cli_with_sigterm_prefix() {
        let config = Config::from_cli(
            Some("SIGTERM"),
            vec![],
            vec![],
            vec!["bash".to_string()],
            vec![],
            false,
            true,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
        assert_eq!(config.criteria.commands, vec!["bash".to_string()]);
        assert!(config.interactive);
    }

    #[test]
    fn test_from_cli_default_signal() {
        let config = Config::from_cli(
            None,
            vec!["user1".to_string()],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_from_cli_with_pids() {
        let config = Config::from_cli(
            Some("HUP"),
            vec![],
            vec![],
            vec![],
            vec![1234, 5678],
            false,
            false,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 1);
        assert_eq!(config.criteria.pids, vec![1234, 5678]);
    }

    #[test]
    fn test_from_cli_invalid_signal() {
        let result = Config::from_cli(
            Some("INVALID"),
            vec![],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            false,
        );

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SkillError::InvalidSignal));
    }

    #[test]
    fn test_from_cli_invalid_signal_number() {
        let result = Config::from_cli(
            Some("99"),
            vec![],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            false,
        );

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SkillError::InvalidSignal));
    }

    #[test]
    fn test_from_cli_all_criteria() {
        let config = Config::from_cli(
            Some("9"),
            vec!["root".to_string(), "user1".to_string()],
            vec!["pts/0".to_string(), "pts/1".to_string()],
            vec!["bash".to_string(), "vim".to_string()],
            vec![1000, 2000],
            true,
            true,
            false,
            true,
        )
        .unwrap();

        assert_eq!(config.signal.number, 9);
        assert_eq!(config.criteria.users.len(), 2);
        assert_eq!(config.criteria.ttys.len(), 2);
        assert_eq!(config.criteria.commands.len(), 2);
        assert_eq!(config.criteria.pids.len(), 2);
        assert!(config.verbose);
        assert!(config.interactive);
    }

    #[test]
    fn test_from_cli_negative_signal() {
        let config = Config::from_cli(
            Some("-9"),
            vec![],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            false,
        )
        .unwrap();

        assert_eq!(config.signal.number, 9);
        assert_eq!(config.signal.name, "KILL");
    }

    #[test]
    fn test_from_cli_case_insensitive_signal() {
        let config = Config::from_cli(
            Some("term"),
            vec![],
            vec![],
            vec![],
            vec![],
            false,
            false,
            false,
            false,
        )
        .unwrap();

        assert_eq!(config.signal.number, 15);
        assert_eq!(config.signal.name, "TERM");
    }

    #[test]
    fn test_config_clone() {
        let config = Config::from_cli(
            Some("KILL"),
            vec!["root".to_string()],
            vec![],
            vec![],
            vec![],
            true,
            false,
            false,
            true,
        )
        .unwrap();

        let cloned = config.clone();

        assert_eq!(cloned.signal.number, config.signal.number);
        assert_eq!(cloned.criteria.users, config.criteria.users);
        assert_eq!(cloned.verbose, config.verbose);
        assert_eq!(cloned.interactive, config.interactive);
    }
}
