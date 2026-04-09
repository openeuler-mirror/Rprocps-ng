//! 运行时配置
//!
//! 定义 snice 命令的运行时配置。

use crate::error::SniceError;
use crate::types::{SelectCriteria, NICE_DEFAULT};

/// CLI 参数构建器
///
/// 用于从 CLI 参数构建 Config 的辅助结构体。
/// 这样可以避免 from_cli 函数参数过多的问题。
#[derive(Debug, Clone, Default)]
pub struct CliParams {
    /// Nice 值
    pub nice_value: i32,
    /// 用户列表
    pub users: Vec<String>,
    /// 终端列表
    pub ttys: Vec<String>,
    /// 命令列表
    pub commands: Vec<String>,
    /// PID 列表
    pub pids: Vec<i32>,
    /// 是否详细输出
    pub verbose: bool,
    /// 是否交互确认
    pub interactive: bool,
    /// 是否为 dry-run 模式
    pub no_action: bool,
}

/// 运行时配置
///
/// 包含 snice 命令执行所需的所有配置信息。
///
/// # 字段
///
/// * `criteria` - 进程选择条件（用户、终端、命令、PID）
/// * `nice_value` - 要设置的 nice 值，默认为 4
/// * `verbose` - 是否启用详细输出模式
/// * `interactive` - 是否启用交互确认模式
///
/// # 示例
///
/// ```
/// use snice::config::Config;
/// use snice::types::SelectCriteria;
///
/// let mut criteria = SelectCriteria::new();
/// criteria.users.push("root".to_string());
///
/// let config = Config {
///     criteria: SelectCriteria::new(),
///     nice_value: 10,
///     verbose: false,
///     interactive: false,
///     no_action: false,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 选择条件
    ///
    /// 用于指定要匹配的进程条件。多个条件之间是 OR 关系。
    pub criteria: SelectCriteria,

    /// Nice 值
    ///
    /// 要设置的进程优先级调整值，范围 -20（最高优先级）到 19（最低优先级）。
    /// 默认值为 4（与原生 procps-ng snice 一致）。
    /// 正值降低优先级，负值提高优先级（需要权限）。
    pub nice_value: i32,

    /// 是否详细输出
    ///
    /// 启用后会显示每个被调整优先级的进程的详细信息。
    pub verbose: bool,

    /// 是否交互确认
    ///
    /// 启用后会在调整每个进程优先级前询问用户确认。
    pub interactive: bool,

    /// 是否为 dry-run 模式（不实际执行操作）
    ///
    /// 启用后只显示将要操作的进程 PID，不实际调整优先级。
    pub no_action: bool,
}

impl Config {
    /// 创建新的配置
    ///
    /// # 参数
    ///
    /// * `criteria` - 进程选择条件
    /// * `nice_value` - 要设置的 nice 值
    /// * `verbose` - 是否详细输出
    /// * `interactive` - 是否交互确认
    pub fn new(
        criteria: SelectCriteria,
        nice_value: i32,
        verbose: bool,
        interactive: bool,
        no_action: bool,
    ) -> Self {
        Self {
            criteria,
            nice_value,
            verbose,
            interactive,
            no_action,
        }
    }

    /// 创建默认配置
    ///
    /// 使用空的选择条件和默认 nice 值（4）。
    pub fn default_config() -> Self {
        Self {
            criteria: SelectCriteria::default(),
            nice_value: NICE_DEFAULT,
            verbose: false,
            interactive: false,
            no_action: false,
        }
    }

    /// 从 CLI 参数构建配置
    ///
    /// # 参数
    ///
    /// * `params` - CLI 参数结构体
    ///
    /// # 返回值
    ///
    /// * `Ok(Config)` - 成功构建配置
    /// * `Err(SniceError)` - 无效的 nice 值
    ///
    /// # 示例
    ///
    /// ```
    /// use snice::config::{Config, CliParams};
    ///
    /// let params = CliParams {
    ///     nice_value: 10,
    ///     users: vec!["root".to_string()],
    ///     ttys: vec![],
    ///     commands: vec![],
    ///     pids: vec![],
    ///     verbose: false,
    ///     interactive: false,
    ///     no_action: false,
    /// };
    ///
    /// let config = Config::from_cli(params).unwrap();
    /// assert_eq!(config.nice_value, 10);
    /// assert_eq!(config.criteria.users, vec!["root".to_string()]);
    /// ```
    pub fn from_cli(params: CliParams) -> Result<Self, SniceError> {
        // 不在这里验证 nice 值范围，让系统调用来处理
        // 这与原生 snice 的行为一致

        // 构建选择条件
        let criteria = SelectCriteria {
            users: params.users,
            ttys: params.ttys,
            commands: params.commands,
            pids: params.pids,
        };

        Ok(Self {
            criteria,
            nice_value: params.nice_value,
            verbose: params.verbose,
            interactive: params.interactive,
            no_action: params.no_action,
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
    use crate::types::{NICE_DEFAULT, NICE_MAX, NICE_MIN};

    /// 测试默认配置
    mod default_config_tests {
        use super::*;

        #[test]
        fn test_default_config_nice_value() {
            let config = Config::default_config();
            assert_eq!(config.nice_value, NICE_DEFAULT);
            assert_eq!(config.nice_value, 4);
        }

        #[test]
        fn test_default_config_criteria_empty() {
            let config = Config::default_config();
            assert!(config.criteria.is_empty());
        }

        #[test]
        fn test_default_config_verbose_false() {
            let config = Config::default_config();
            assert!(!config.verbose);
        }

        #[test]
        fn test_default_config_interactive_false() {
            let config = Config::default_config();
            assert!(!config.interactive);
        }

        #[test]
        fn test_default_trait() {
            let config = Config::default();
            assert_eq!(config.nice_value, NICE_DEFAULT);
            assert!(config.criteria.is_empty());
            assert!(!config.verbose);
            assert!(!config.interactive);
        }
    }

    /// 测试 new() 构造函数
    mod new_tests {
        use super::*;

        #[test]
        fn test_new_with_all_params() {
            let mut criteria = SelectCriteria::new();
            criteria.users.push("root".to_string());

            let config = Config::new(criteria, 10, true, true, false);

            assert_eq!(config.nice_value, 10);
            assert_eq!(config.criteria.users, vec!["root".to_string()]);
            assert!(config.verbose);
            assert!(config.interactive);
        }

        #[test]
        fn test_new_with_negative_nice() {
            let criteria = SelectCriteria::new();
            let config = Config::new(criteria, -10, false, false, false);
            assert_eq!(config.nice_value, -10);
        }
    }

    /// 测试 from_cli() 方法
    mod from_cli_tests {
        use super::*;

        #[test]
        fn test_from_cli_default_nice() {
            let params = CliParams {
                nice_value: NICE_DEFAULT,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, NICE_DEFAULT);
        }

        #[test]
        fn test_from_cli_with_users() {
            let params = CliParams {
                nice_value: 4,
                users: vec!["root".to_string(), "user1".to_string()],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.criteria.users.len(), 2);
            assert_eq!(config.criteria.users[0], "root");
            assert_eq!(config.criteria.users[1], "user1");
        }

        #[test]
        fn test_from_cli_with_ttys() {
            let params = CliParams {
                nice_value: 4,
                users: vec![],
                ttys: vec!["pts/0".to_string(), "pts/1".to_string()],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.criteria.ttys.len(), 2);
            assert_eq!(config.criteria.ttys[0], "pts/0");
        }

        #[test]
        fn test_from_cli_with_commands() {
            let params = CliParams {
                nice_value: 4,
                users: vec![],
                ttys: vec![],
                commands: vec!["bash".to_string(), "vim".to_string()],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.criteria.commands.len(), 2);
            assert_eq!(config.criteria.commands[0], "bash");
        }

        #[test]
        fn test_from_cli_with_pids() {
            let params = CliParams {
                nice_value: 4,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![1234, 5678],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.criteria.pids.len(), 2);
            assert_eq!(config.criteria.pids[0], 1234);
            assert_eq!(config.criteria.pids[1], 5678);
        }

        #[test]
        fn test_from_cli_verbose_true() {
            let params = CliParams {
                nice_value: 4,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: true,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert!(config.verbose);
            assert!(!config.interactive);
        }

        #[test]
        fn test_from_cli_interactive_true() {
            let params = CliParams {
                nice_value: 4,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: true,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert!(!config.verbose);
            assert!(config.interactive);
        }

        #[test]
        fn test_from_cli_all_options() {
            let params = CliParams {
                nice_value: 10,
                users: vec!["root".to_string()],
                ttys: vec!["pts/0".to_string()],
                commands: vec!["bash".to_string()],
                pids: vec![1234],
                verbose: true,
                interactive: true,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, 10);
            assert_eq!(config.criteria.users.len(), 1);
            assert_eq!(config.criteria.ttys.len(), 1);
            assert_eq!(config.criteria.commands.len(), 1);
            assert_eq!(config.criteria.pids.len(), 1);
            assert!(config.verbose);
            assert!(config.interactive);
        }

        #[test]
        fn test_from_cli_nice_min() {
            let params = CliParams {
                nice_value: NICE_MIN,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, NICE_MIN);
            assert_eq!(config.nice_value, -20);
        }

        #[test]
        fn test_from_cli_nice_max() {
            let params = CliParams {
                nice_value: NICE_MAX,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, NICE_MAX);
            assert_eq!(config.nice_value, 19);
        }

        #[test]
        fn test_from_cli_nice_zero() {
            let params = CliParams {
                nice_value: 0,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, 0);
        }

        #[test]
        fn test_from_cli_negative_nice() {
            let params = CliParams {
                nice_value: -10,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, -10);
        }

        #[test]
        fn test_from_cli_positive_nice() {
            let params = CliParams {
                nice_value: 15,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            assert_eq!(config.nice_value, 15);
        }
    }

    /// 测试超出范围的 nice 值（不在配置阶段验证，由系统调用处理）
    mod out_of_range_nice_tests {
        use super::*;

        #[test]
        fn test_from_cli_nice_below_min() {
            // 配置阶段不验证，应该成功创建配置
            let params = CliParams {
                nice_value: -21,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let result = Config::from_cli(params);
            assert!(result.is_ok());
            let config = result.unwrap();
            assert_eq!(config.nice_value, -21);
        }

        #[test]
        fn test_from_cli_nice_above_max() {
            // 配置阶段不验证，应该成功创建配置
            let params = CliParams {
                nice_value: 20,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let result = Config::from_cli(params);
            assert!(result.is_ok());
            let config = result.unwrap();
            assert_eq!(config.nice_value, 20);
        }

        #[test]
        fn test_from_cli_nice_very_negative() {
            // 配置阶段不验证，应该成功创建配置
            let params = CliParams {
                nice_value: -100,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let result = Config::from_cli(params);
            assert!(result.is_ok());
            let config = result.unwrap();
            assert_eq!(config.nice_value, -100);
        }

        #[test]
        fn test_from_cli_nice_very_positive() {
            // 配置阶段不验证，应该成功创建配置
            let params = CliParams {
                nice_value: 100,
                users: vec![],
                ttys: vec![],
                commands: vec![],
                pids: vec![],
                verbose: false,
                interactive: false,
                no_action: false,
            };
            let result = Config::from_cli(params);
            assert!(result.is_ok());
            let config = result.unwrap();
            assert_eq!(config.nice_value, 100);
        }
    }

    /// 测试 Config 的 Clone trait
    mod clone_tests {
        use super::*;

        #[test]
        fn test_config_clone() {
            let params = CliParams {
                nice_value: 10,
                users: vec!["root".to_string()],
                ttys: vec!["pts/0".to_string()],
                commands: vec!["bash".to_string()],
                pids: vec![1234],
                verbose: true,
                interactive: true,
                no_action: false,
            };
            let config = Config::from_cli(params).unwrap();

            let cloned = config.clone();

            assert_eq!(cloned.nice_value, config.nice_value);
            assert_eq!(cloned.criteria.users, config.criteria.users);
            assert_eq!(cloned.criteria.ttys, config.criteria.ttys);
            assert_eq!(cloned.criteria.commands, config.criteria.commands);
            assert_eq!(cloned.criteria.pids, config.criteria.pids);
            assert_eq!(cloned.verbose, config.verbose);
            assert_eq!(cloned.interactive, config.interactive);
        }
    }

    /// 测试 Config 的 Debug trait
    mod debug_tests {
        use super::*;

        #[test]
        fn test_config_debug() {
            let config = Config::default();
            let debug_str = format!("{:?}", config);

            assert!(debug_str.contains("Config"));
            assert!(debug_str.contains("nice_value"));
            assert!(debug_str.contains("criteria"));
            assert!(debug_str.contains("verbose"));
            assert!(debug_str.contains("interactive"));
        }
    }
}
