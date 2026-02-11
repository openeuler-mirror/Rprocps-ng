//! 配置管理
//!
//! 本模块负责配置的构建、验证和管理。
//! 提供配置构建器和默认值设置。

use crate::types::{ColorMode, Config, DiffMode, ExitCondition};

impl Config {
    /// 从 clap::ArgMatches 构建配置
    ///
    /// # 参数
    ///
    /// - `matches`: clap 解析后的参数匹配结果
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 成功构建的配置对象
    /// - `Err(String)`: 构建失败，包含错误信息
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::types::Config;
    /// use watch::cli::build_cli;
    ///
    /// let cli = build_cli();
    /// let matches = cli.get_matches_from(vec!["watch", "-n", "1", "date"]);
    /// let config = Config::from_matches(&matches).unwrap();
    /// assert_eq!(config.interval, 1.0);
    /// ```
    pub fn from_matches(matches: &clap::ArgMatches) -> Result<Self, String> {
        let mut config = Config::new();
        
        // 提取 interval
        if let Some(&interval) = matches.get_one::<f64>("interval") {
            config.interval = interval;
        }
        
        // 提取布尔标志
        config.precise = matches.get_flag("precise");
        config.show_title = !matches.get_flag("no-title");
        config.wrap = !matches.get_flag("no-wrap");
        config.use_exec = matches.get_flag("exec");
        config.beep_on_error = matches.get_flag("beep");
        config.rerun_on_resize = !matches.get_flag("no-rerun");
        
        // 提取颜色模式
        if matches.get_flag("color") {
            config.color_mode = ColorMode::Always;
        } else if matches.get_flag("no-color") {
            config.color_mode = ColorMode::Never;
        }
        
        // 提取差异模式
        if let Some(diff_value) = matches.get_one::<String>("differences") {
            config.diff_mode = Some(match diff_value.as_str() {
                "permanent" | "cumulative" => DiffMode::Permanent,
                _ => return Err(format!("Invalid differences mode '{}'. Valid values: permanent, cumulative", diff_value)),
            });
        } else if matches.contains_id("differences") {
            // 如果 differences 标志存在但没有值，使用默认值
            config.diff_mode = Some(DiffMode::Permanent);
        }
        
        // 提取退出条件
        if matches.get_flag("errexit") {
            config.exit_condition = ExitCondition::OnError;
        } else if matches.get_flag("chgexit") {
            config.exit_condition = ExitCondition::OnChange;
        } else if let Some(&cycles) = matches.get_one::<usize>("equexit") {
            if cycles == 0 {
                return Err("Equexit cycles must be positive".to_string());
            }
            config.exit_condition = ExitCondition::OnNoChange(cycles);
        }
        
        // 提取命令
        if let Some(cmd) = matches.get_many::<String>("command") {
            config.command = cmd.map(|s| s.to_string()).collect();
        }
        
        // 验证配置
        config.validate()?;
        
        Ok(config)
    }
}

/// 配置构建器
///
/// 提供便捷的链式调用方式来构建配置对象。
///
/// # 示例
///
/// ```
/// use watch::config::ConfigBuilder;
/// use watch::types::ColorMode;
///
/// let config = ConfigBuilder::new()
///     .interval(1.0)
///     .precise(true)
///     .color_mode(ColorMode::Always)
///     .command(vec!["date".to_string()])
///     .build()
///     .unwrap();
///
/// assert_eq!(config.interval, 1.0);
/// assert!(config.precise);
/// ```
#[derive(Debug, Clone)]
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// 创建新的配置构建器
    ///
    /// 使用默认配置值初始化。
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new();
    /// ```
    pub fn new() -> Self {
        Self {
            config: Config::new(),
        }
    }

    /// 设置执行间隔（秒）
    ///
    /// # 参数
    ///
    /// - `interval`: 执行间隔，必须大于 0
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().interval(1.5);
    /// ```
    pub fn interval(mut self, interval: f64) -> Self {
        self.config.interval = interval;
        self
    }

    /// 设置是否使用精确间隔模式
    ///
    /// # 参数
    ///
    /// - `precise`: true 表示使用精确模式
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().precise(true);
    /// ```
    pub fn precise(mut self, precise: bool) -> Self {
        self.config.precise = precise;
        self
    }

    /// 设置是否显示标题栏
    ///
    /// # 参数
    ///
    /// - `show_title`: true 表示显示标题栏
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().show_title(false);
    /// ```
    pub fn show_title(mut self, show_title: bool) -> Self {
        self.config.show_title = show_title;
        self
    }

    /// 设置是否启用自动换行
    ///
    /// # 参数
    ///
    /// - `wrap`: true 表示启用自动换行
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().wrap(false);
    /// ```
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.config.wrap = wrap;
        self
    }

    /// 设置是否使用 exec 模式
    ///
    /// # 参数
    ///
    /// - `use_exec`: true 表示直接执行命令，false 表示通过 shell 执行
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().use_exec(true);
    /// ```
    pub fn use_exec(mut self, use_exec: bool) -> Self {
        self.config.use_exec = use_exec;
        self
    }

    /// 设置颜色模式
    ///
    /// # 参数
    ///
    /// - `color_mode`: 颜色模式（Auto/Always/Never）
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    /// use watch::types::ColorMode;
    ///
    /// let builder = ConfigBuilder::new().color_mode(ColorMode::Always);
    /// ```
    pub fn color_mode(mut self, color_mode: ColorMode) -> Self {
        self.config.color_mode = color_mode;
        self
    }

    /// 设置差异高亮模式
    ///
    /// # 参数
    ///
    /// - `diff_mode`: 差异模式（None 表示不启用）
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    /// use watch::types::DiffMode;
    ///
    /// let builder = ConfigBuilder::new().diff_mode(Some(DiffMode::Permanent));
    /// ```
    pub fn diff_mode(mut self, diff_mode: Option<DiffMode>) -> Self {
        self.config.diff_mode = diff_mode;
        self
    }

    /// 设置退出条件
    ///
    /// # 参数
    ///
    /// - `exit_condition`: 退出条件
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    /// use watch::types::ExitCondition;
    ///
    /// let builder = ConfigBuilder::new().exit_condition(ExitCondition::OnError);
    /// ```
    pub fn exit_condition(mut self, exit_condition: ExitCondition) -> Self {
        self.config.exit_condition = exit_condition;
        self
    }

    /// 设置是否在错误时蜂鸣
    ///
    /// # 参数
    ///
    /// - `beep_on_error`: true 表示在错误时蜂鸣
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().beep_on_error(true);
    /// ```
    pub fn beep_on_error(mut self, beep_on_error: bool) -> Self {
        self.config.beep_on_error = beep_on_error;
        self
    }

    /// 设置终端大小改变时是否重新运行
    ///
    /// # 参数
    ///
    /// - `rerun_on_resize`: true 表示重新运行
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new().rerun_on_resize(false);
    /// ```
    pub fn rerun_on_resize(mut self, rerun_on_resize: bool) -> Self {
        self.config.rerun_on_resize = rerun_on_resize;
        self
    }

    /// 设置要执行的命令
    ///
    /// # 参数
    ///
    /// - `command`: 命令及其参数
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let builder = ConfigBuilder::new()
    ///     .command(vec!["echo".to_string(), "hello".to_string()]);
    /// ```
    pub fn command(mut self, command: Vec<String>) -> Self {
        self.config.command = command;
        self
    }

    /// 构建配置对象
    ///
    /// 验证配置的有效性并返回最终的配置对象。
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 有效的配置对象
    /// - `Err(String)`: 配置无效，包含错误信息
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::config::ConfigBuilder;
    ///
    /// let config = ConfigBuilder::new()
    ///     .interval(1.0)
    ///     .command(vec!["date".to_string()])
    ///     .build()
    ///     .unwrap();
    /// ```
    pub fn build(self) -> Result<Config, String> {
        self.config.validate()?;
        Ok(self.config)
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 配置验证辅助函数
impl Config {
    /// 验证间隔值是否有效
    ///
    /// # 参数
    ///
    /// - `interval`: 要验证的间隔值
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 间隔值有效
    /// - `Err(String)`: 间隔值无效
    pub fn validate_interval(interval: f64) -> Result<(), String> {
        if interval <= 0.0 {
            return Err(format!(
                "Interval must be greater than 0, got {}. Use a positive number (e.g., 1.0, 2.5)",
                interval
            ));
        }
        if interval.is_nan() {
            return Err(
                "Interval cannot be NaN (Not a Number). Please provide a valid number.".to_string(),
            );
        }
        if interval.is_infinite() {
            return Err("Interval cannot be infinite. Please provide a finite number.".to_string());
        }
        Ok(())
    }

    /// 验证命令是否有效
    ///
    /// # 参数
    ///
    /// - `command`: 要验证的命令
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 命令有效
    /// - `Err(String)`: 命令无效
    pub fn validate_command(command: &[String]) -> Result<(), String> {
        if command.is_empty() {
            return Err(
                "Command cannot be empty. Please specify a command to execute.".to_string(),
            );
        }
        if command[0].is_empty() {
            return Err(
                "Command name cannot be empty. The first argument must be a valid command."
                    .to_string(),
            );
        }
        Ok(())
    }

    /// 验证退出条件是否有效
    ///
    /// # 参数
    ///
    /// - `exit_condition`: 要验证的退出条件
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 退出条件有效
    /// - `Err(String)`: 退出条件无效
    pub fn validate_exit_condition(exit_condition: &ExitCondition) -> Result<(), String> {
        if let ExitCondition::OnNoChange(cycles) = exit_condition {
            if *cycles == 0 {
                return Err("Equexit cycles must be greater than 0. Specify how many consecutive unchanged outputs should trigger exit.".to_string());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_new() {
        let builder = ConfigBuilder::new();
        assert_eq!(builder.config.interval, 2.0);
        assert!(!builder.config.precise);
    }

    #[test]
    fn test_builder_interval() {
        let config = ConfigBuilder::new()
            .interval(1.5)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert_eq!(config.interval, 1.5);
    }

    #[test]
    fn test_builder_precise() {
        let config = ConfigBuilder::new()
            .precise(true)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(config.precise);
    }

    #[test]
    fn test_builder_show_title() {
        let config = ConfigBuilder::new()
            .show_title(false)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(!config.show_title);
    }

    #[test]
    fn test_builder_wrap() {
        let config = ConfigBuilder::new()
            .wrap(false)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(!config.wrap);
    }

    #[test]
    fn test_builder_use_exec() {
        let config = ConfigBuilder::new()
            .use_exec(true)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(config.use_exec);
    }

    #[test]
    fn test_builder_color_mode() {
        let config = ConfigBuilder::new()
            .color_mode(ColorMode::Always)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_builder_diff_mode() {
        let config = ConfigBuilder::new()
            .diff_mode(Some(DiffMode::Permanent))
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_builder_exit_condition() {
        let config = ConfigBuilder::new()
            .exit_condition(ExitCondition::OnError)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnError);
    }

    #[test]
    fn test_builder_beep_on_error() {
        let config = ConfigBuilder::new()
            .beep_on_error(true)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(config.beep_on_error);
    }

    #[test]
    fn test_builder_rerun_on_resize() {
        let config = ConfigBuilder::new()
            .rerun_on_resize(false)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();
        assert!(!config.rerun_on_resize);
    }

    #[test]
    fn test_builder_command() {
        let config = ConfigBuilder::new()
            .command(vec!["echo".to_string(), "hello".to_string()])
            .build()
            .unwrap();
        assert_eq!(
            config.command,
            vec!["echo".to_string(), "hello".to_string()]
        );
    }

    #[test]
    fn test_builder_chain() {
        let config = ConfigBuilder::new()
            .interval(1.0)
            .precise(true)
            .show_title(false)
            .color_mode(ColorMode::Always)
            .command(vec!["date".to_string()])
            .build()
            .unwrap();

        assert_eq!(config.interval, 1.0);
        assert!(config.precise);
        assert!(!config.show_title);
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_builder_validation_no_command() {
        let result = ConfigBuilder::new().build();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("command"));
    }

    #[test]
    fn test_builder_validation_invalid_interval() {
        let result = ConfigBuilder::new()
            .interval(0.0)
            .command(vec!["date".to_string()])
            .build();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_lowercase().contains("interval"));
    }

    #[test]
    fn test_builder_default() {
        let builder = ConfigBuilder::default();
        assert_eq!(builder.config.interval, 2.0);
    }

    #[test]
    fn test_validate_interval_valid() {
        assert!(Config::validate_interval(1.0).is_ok());
        assert!(Config::validate_interval(0.1).is_ok());
        assert!(Config::validate_interval(100.0).is_ok());
    }

    #[test]
    fn test_validate_interval_zero() {
        let result = Config::validate_interval(0.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_validate_interval_negative() {
        let result = Config::validate_interval(-1.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_validate_interval_nan() {
        let result = Config::validate_interval(f64::NAN);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("NaN"));
    }

    #[test]
    fn test_validate_interval_infinite() {
        let result = Config::validate_interval(f64::INFINITY);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("infinite"));
    }

    #[test]
    fn test_validate_command_valid() {
        assert!(Config::validate_command(&["echo".to_string()]).is_ok());
        assert!(Config::validate_command(&["ls".to_string(), "-l".to_string()]).is_ok());
    }

    #[test]
    fn test_validate_command_empty() {
        let result = Config::validate_command(&[]);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot be empty"));
    }

    #[test]
    fn test_validate_command_empty_name() {
        let result = Config::validate_command(&["".to_string()]);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("name cannot be empty"));
    }

    #[test]
    fn test_validate_exit_condition_valid() {
        assert!(Config::validate_exit_condition(&ExitCondition::UserInterrupt).is_ok());
        assert!(Config::validate_exit_condition(&ExitCondition::OnError).is_ok());
        assert!(Config::validate_exit_condition(&ExitCondition::OnChange).is_ok());
        assert!(Config::validate_exit_condition(&ExitCondition::OnNoChange(1)).is_ok());
        assert!(Config::validate_exit_condition(&ExitCondition::OnNoChange(10)).is_ok());
    }

    #[test]
    fn test_validate_exit_condition_zero_cycles() {
        let result = Config::validate_exit_condition(&ExitCondition::OnNoChange(0));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be greater than 0"));
    }
}


    // Config::from_matches 测试
    #[test]
    fn test_from_matches_simple() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        
        assert_eq!(config.command, vec!["date".to_string()]);
        assert_eq!(config.interval, 2.0);
    }

    #[test]
    fn test_from_matches_with_interval() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "-n", "1.5", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        
        assert_eq!(config.interval, 1.5);
    }

    #[test]
    fn test_from_matches_with_flags() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "-p", "-t", "-w", "-x", "-b", "-r", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        
        assert!(config.precise);
        assert!(!config.show_title);
        assert!(!config.wrap);
        assert!(config.use_exec);
        assert!(config.beep_on_error);
        assert!(!config.rerun_on_resize);
    }

    #[test]
    fn test_from_matches_color_modes() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        
        // Test -c
        let matches = cli.clone().get_matches_from(vec!["watch", "-c", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        assert_eq!(config.color_mode, ColorMode::Always);
        
        // Test -C
        let matches = cli.get_matches_from(vec!["watch", "-C", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        assert_eq!(config.color_mode, ColorMode::Never);
    }

    #[test]
    fn test_from_matches_diff_mode() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "-d", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_from_matches_exit_conditions() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        
        // Test -e
        let matches = cli.clone().get_matches_from(vec!["watch", "-e", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnError);
        
        // Test -g
        let matches = cli.clone().get_matches_from(vec!["watch", "-g", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnChange);
        
        // Test -q
        let matches = cli.get_matches_from(vec!["watch", "-q", "5", "date"]);
        let config = Config::from_matches(&matches).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
    }

    #[test]
    fn test_from_matches_equexit_zero() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "-q", "0", "date"]);
        let result = Config::from_matches(&matches);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("positive"));
    }

    #[test]
    fn test_from_matches_invalid_interval() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec!["watch", "-n", "0", "date"]);
        let result = Config::from_matches(&matches);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_from_matches_complex() {
        use crate::cli::build_cli;
        
        let cli = build_cli();
        let matches = cli.get_matches_from(vec![
            "watch", "-n", "0.5", "-p", "-t", "-d", "-c", "-e", "ls", "-la"
        ]);
        let config = Config::from_matches(&matches).unwrap();
        
        assert_eq!(config.interval, 0.5);
        assert!(config.precise);
        assert!(!config.show_title);
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
        assert_eq!(config.color_mode, ColorMode::Always);
        assert_eq!(config.exit_condition, ExitCondition::OnError);
        assert_eq!(config.command, vec!["ls".to_string(), "-la".to_string()]);
    }
