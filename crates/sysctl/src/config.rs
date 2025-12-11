//! sysctl 运行时配置
//!
//! 本模块定义了 sysctl 命令的运行时配置结构。

use crate::types::{Operation, OutputMode};

/// 运行时配置
///
/// 包含 sysctl 命令执行所需的所有配置选项。
///
/// # 示例
///
/// ```rust
/// use sysctl::config::Config;
/// use sysctl::types::{Operation, OutputMode};
///
/// // 使用默认配置
/// let config = Config::default();
/// assert!(matches!(config.operation, Operation::DisplayAll));
/// assert!(matches!(config.output_mode, OutputMode::Standard));
///
/// // 使用 builder 模式创建配置
/// let config = Config::default()
///     .with_operation(Operation::Read(vec!["kernel.hostname".to_string()]))
///     .with_output_mode(OutputMode::ValuesOnly)
///     .with_quiet(true);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// 操作类型
    ///
    /// 定义 sysctl 要执行的操作，如显示所有参数、读取、写入等。
    pub operation: Operation,

    /// 输出模式
    ///
    /// 控制输出格式，如标准模式、仅名称、仅值或二进制模式。
    pub output_mode: OutputMode,

    /// 忽略错误
    ///
    /// 当设置为 true 时，遇到错误会继续执行而不是立即退出。
    /// 对应 `-e/--ignore` 选项。
    pub ignore_errors: bool,

    /// 静默模式
    ///
    /// 当设置为 true 时，写入操作不显示设置的值。
    /// 对应 `-q/--quiet` 选项。
    pub quiet: bool,

    /// 模拟运行
    ///
    /// 当设置为 true 时，显示将要执行的操作但不实际执行。
    /// 对应 `--dry-run` 选项。
    pub dry_run: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            operation: Operation::DisplayAll,
            output_mode: OutputMode::default(),
            ignore_errors: false,
            quiet: false,
            dry_run: false,
        }
    }
}

impl Config {
    /// 创建一个新的 Config 实例
    ///
    /// # 参数
    ///
    /// * `operation` - 操作类型
    /// * `output_mode` - 输出模式
    /// * `ignore_errors` - 是否忽略错误
    /// * `quiet` - 是否静默模式
    /// * `dry_run` - 是否模拟运行
    pub fn new(
        operation: Operation,
        output_mode: OutputMode,
        ignore_errors: bool,
        quiet: bool,
        dry_run: bool,
    ) -> Self {
        Self {
            operation,
            output_mode,
            ignore_errors,
            quiet,
            dry_run,
        }
    }

    /// 设置操作类型
    ///
    /// # 参数
    ///
    /// * `operation` - 新的操作类型
    pub fn with_operation(mut self, operation: Operation) -> Self {
        self.operation = operation;
        self
    }

    /// 设置输出模式
    ///
    /// # 参数
    ///
    /// * `output_mode` - 新的输出模式
    pub fn with_output_mode(mut self, output_mode: OutputMode) -> Self {
        self.output_mode = output_mode;
        self
    }

    /// 设置是否忽略错误
    ///
    /// # 参数
    ///
    /// * `ignore_errors` - 是否忽略错误
    pub fn with_ignore_errors(mut self, ignore_errors: bool) -> Self {
        self.ignore_errors = ignore_errors;
        self
    }

    /// 设置是否静默模式
    ///
    /// # 参数
    ///
    /// * `quiet` - 是否静默模式
    pub fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// 设置是否模拟运行
    ///
    /// # 参数
    ///
    /// * `dry_run` - 是否模拟运行
    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// 检查是否应该显示输出
    ///
    /// 在静默模式下，写入操作不应显示输出。
    pub fn should_show_output(&self) -> bool {
        !self.quiet
    }

    /// 检查是否应该实际执行写入操作
    ///
    /// 在模拟运行模式下，不应实际执行写入。
    pub fn should_execute_write(&self) -> bool {
        !self.dry_run
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(matches!(config.operation, Operation::DisplayAll));
        assert!(matches!(config.output_mode, OutputMode::Standard));
        assert!(!config.ignore_errors);
        assert!(!config.quiet);
        assert!(!config.dry_run);
    }

    #[test]
    fn test_config_new() {
        let config = Config::new(
            Operation::Read(vec!["kernel.hostname".to_string()]),
            OutputMode::ValuesOnly,
            true,
            true,
            true,
        );
        assert!(matches!(config.operation, Operation::Read(_)));
        assert!(matches!(config.output_mode, OutputMode::ValuesOnly));
        assert!(config.ignore_errors);
        assert!(config.quiet);
        assert!(config.dry_run);
    }

    #[test]
    fn test_config_with_operation() {
        let config = Config::default().with_operation(Operation::Write(vec![(
            "key".to_string(),
            "value".to_string(),
        )]));
        assert!(matches!(config.operation, Operation::Write(_)));
    }

    #[test]
    fn test_config_with_output_mode() {
        let config = Config::default().with_output_mode(OutputMode::NamesOnly);
        assert!(matches!(config.output_mode, OutputMode::NamesOnly));
    }

    #[test]
    fn test_config_with_ignore_errors() {
        let config = Config::default().with_ignore_errors(true);
        assert!(config.ignore_errors);
    }

    #[test]
    fn test_config_with_quiet() {
        let config = Config::default().with_quiet(true);
        assert!(config.quiet);
    }

    #[test]
    fn test_config_with_dry_run() {
        let config = Config::default().with_dry_run(true);
        assert!(config.dry_run);
    }

    #[test]
    fn test_config_builder_chain() {
        let config = Config::default()
            .with_operation(Operation::LoadFile(Some("/etc/sysctl.conf".to_string())))
            .with_output_mode(OutputMode::Binary)
            .with_ignore_errors(true)
            .with_quiet(true)
            .with_dry_run(true);

        assert!(matches!(config.operation, Operation::LoadFile(_)));
        assert!(matches!(config.output_mode, OutputMode::Binary));
        assert!(config.ignore_errors);
        assert!(config.quiet);
        assert!(config.dry_run);
    }

    #[test]
    fn test_config_should_show_output() {
        let config = Config::default();
        assert!(config.should_show_output());

        let quiet_config = Config::default().with_quiet(true);
        assert!(!quiet_config.should_show_output());
    }

    #[test]
    fn test_config_should_execute_write() {
        let config = Config::default();
        assert!(config.should_execute_write());

        let dry_run_config = Config::default().with_dry_run(true);
        assert!(!dry_run_config.should_execute_write());
    }

    #[test]
    fn test_config_clone() {
        let config = Config::default()
            .with_operation(Operation::Read(vec!["test".to_string()]))
            .with_quiet(true);
        let cloned = config.clone();
        assert_eq!(config, cloned);
    }

    #[test]
    fn test_config_equality() {
        let config1 = Config::default();
        let config2 = Config::default();
        assert_eq!(config1, config2);

        let config3 = Config::default().with_quiet(true);
        assert_ne!(config1, config3);
    }

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("operation"));
        assert!(debug_str.contains("output_mode"));
    }
}
