//! 主运行循环
//!
//! 本模块实现 watch 命令的主运行循环，协调所有其他模块：
//! - 初始化所有组件
//! - 执行主循环
//! - 处理退出条件
//! - 清理资源

use crate::differ::OutputDiffer;
use crate::display::{DisplayConfig, DisplayManager};
use crate::executor::CommandExecutor;
use crate::timer::IntervalTimer;
use crate::types::{Config, WatchError};

/// Watch 主运行器
///
/// 协调所有组件，实现 watch 命令的主要功能。
///
/// # 组件
///
/// - `config`: 运行配置
/// - `executor`: 命令执行器
/// - `differ`: 输出差异检测器
/// - `display`: 显示管理器
/// - `timer`: 间隔定时器
/// - `no_change_count`: 连续无变化的次数（用于 --equexit）
/// - `previous_output`: 上一次的输出（用于差异检测）
///
/// # 示例
///
/// ```no_run
/// use watch::runner::WatchRunner;
/// use watch::types::Config;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let mut config = Config::new();
/// config.command = vec!["date".to_string()];
/// config.interval = 2.0;
///
/// let runner = WatchRunner::new(config)?;
/// // runner.run().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct WatchRunner {
    /// 运行配置
    config: Config,

    /// 命令执行器
    executor: CommandExecutor,

    /// 输出差异检测器
    differ: Option<OutputDiffer>,

    /// 显示管理器
    display: DisplayManager,

    /// 间隔定时器
    timer: IntervalTimer,

    /// 连续无变化的次数
    no_change_count: usize,

    /// 上一次的输出
    previous_output: Option<String>,
}

impl WatchRunner {
    /// 创建新的 Watch 运行器
    ///
    /// 初始化所有组件并准备运行。
    ///
    /// # 参数
    ///
    /// - `config`: Watch 配置
    ///
    /// # 返回值
    ///
    /// - `Ok(WatchRunner)`: 成功创建运行器
    /// - `Err(WatchError)`: 创建失败
    ///
    /// # 错误
    ///
    /// 如果配置无效或无法初始化组件，将返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    /// config.interval = 2.0;
    ///
    /// let runner = WatchRunner::new(config)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(config: Config) -> Result<Self, WatchError> {
        // 验证配置
        config.validate().map_err(WatchError::ConfigError)?;

        // 创建命令执行器
        let executor = CommandExecutor::new(config.use_exec);

        // 创建差异检测器（如果启用了差异模式）
        let differ = config.diff_mode.map(OutputDiffer::new);

        // 创建显示配置
        let display_config = DisplayConfig::new(
            config.show_title,
            config.wrap,
            config.color_mode,
            config.diff_mode,
        );

        // 创建显示管理器
        let display = DisplayManager::new(display_config)?;

        // 创建间隔定时器
        let timer = IntervalTimer::new(config.interval, config.precise);

        Ok(Self {
            config,
            executor,
            differ,
            display,
            timer,
            no_change_count: 0,
            previous_output: None,
        })
    }

    /// 获取配置的引用
    ///
    /// # 返回值
    ///
    /// 配置的不可变引用
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 获取执行器的引用
    ///
    /// # 返回值
    ///
    /// 执行器的不可变引用
    pub fn executor(&self) -> &CommandExecutor {
        &self.executor
    }

    /// 获取显示管理器的引用
    ///
    /// # 返回值
    ///
    /// 显示管理器的不可变引用
    pub fn display(&self) -> &DisplayManager {
        &self.display
    }

    /// 获取显示管理器的可变引用
    ///
    /// # 返回值
    ///
    /// 显示管理器的可变引用
    pub fn display_mut(&mut self) -> &mut DisplayManager {
        &mut self.display
    }

    /// 获取定时器的引用
    ///
    /// # 返回值
    ///
    /// 定时器的不可变引用
    pub fn timer(&self) -> &IntervalTimer {
        &self.timer
    }

    /// 获取定时器的可变引用
    ///
    /// # 返回值
    ///
    /// 定时器的可变引用
    pub fn timer_mut(&mut self) -> &mut IntervalTimer {
        &mut self.timer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ColorMode, DiffMode, ExitCondition};

    #[test]
    fn test_new_with_valid_config() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "test".to_string()];
        config.interval = 2.0;

        let result = WatchRunner::new(config);
        assert!(result.is_ok());

        let runner = result.unwrap();
        assert_eq!(runner.config().interval, 2.0);
        assert_eq!(runner.config().command, vec!["echo", "test"]);
        assert_eq!(runner.no_change_count, 0);
        assert!(runner.previous_output.is_none());
    }

    #[test]
    fn test_new_with_invalid_config_empty_command() {
        let config = Config::new(); // 空命令

        let result = WatchRunner::new(config);
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ConfigError(msg) => {
                assert!(msg.contains("command"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_new_with_invalid_config_zero_interval() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = 0.0;

        let result = WatchRunner::new(config);
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ConfigError(msg) => {
                assert!(msg.contains("interval"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_new_initializes_executor() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.use_exec = true;

        let runner = WatchRunner::new(config).unwrap();
        let _executor = runner.executor();
    }

    #[test]
    fn test_new_initializes_display() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.show_title = false;
        config.wrap = false;

        let runner = WatchRunner::new(config).unwrap();
        assert!(!runner.display().config().show_title);
        assert!(!runner.display().config().wrap);
    }

    #[test]
    fn test_new_initializes_timer() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.interval = 1.5;
        config.precise = true;

        let runner = WatchRunner::new(config).unwrap();
        // 定时器应该被正确初始化
        let _timer = runner.timer();
    }

    #[test]
    fn test_new_with_diff_mode() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.diff_mode = Some(DiffMode::Permanent);

        let runner = WatchRunner::new(config).unwrap();
        assert!(runner.differ.is_some());
        assert_eq!(runner.differ.as_ref().unwrap().mode(), DiffMode::Permanent);
    }

    #[test]
    fn test_new_without_diff_mode() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.diff_mode = None;

        let runner = WatchRunner::new(config).unwrap();
        assert!(runner.differ.is_none());
    }

    #[test]
    fn test_accessors() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "test".to_string()];
        config.interval = 3.0;

        let mut runner = WatchRunner::new(config).unwrap();

        // 测试配置访问
        assert_eq!(runner.config().interval, 3.0);
        assert_eq!(runner.config().command, vec!["echo", "test"]);

        // 测试执行器访问
        let _executor = runner.executor();

        // 测试显示管理器访问
        let _display = runner.display();
        let _display_mut = runner.display_mut();

        // 测试定时器访问
        let _timer = runner.timer();
        let _timer_mut = runner.timer_mut();
    }

    #[test]
    fn test_new_with_all_options() {
        let mut config = Config::new();
        config.command = vec!["ps".to_string(), "aux".to_string()];
        config.interval = 0.5;
        config.precise = true;
        config.show_title = false;
        config.wrap = false;
        config.use_exec = true;
        config.color_mode = ColorMode::Always;
        config.diff_mode = Some(DiffMode::Temporary);
        config.exit_condition = ExitCondition::OnError;
        config.beep_on_error = true;
        config.rerun_on_resize = false;

        let runner = WatchRunner::new(config).unwrap();

        assert_eq!(runner.config().interval, 0.5);
        assert!(runner.config().precise);
        assert!(!runner.config().show_title);
        assert!(!runner.config().wrap);
        assert!(runner.config().use_exec);
        assert_eq!(runner.config().color_mode, ColorMode::Always);
        assert_eq!(runner.config().diff_mode, Some(DiffMode::Temporary));
        assert_eq!(runner.config().exit_condition, ExitCondition::OnError);
        assert!(runner.config().beep_on_error);
        assert!(!runner.config().rerun_on_resize);
    }
}
