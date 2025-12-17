//! 运行时配置模块
//!
//! 本模块定义了 kill 命令的运行时配置，将命令行参数转换为
//! 结构化的配置对象。
//!
//! # 核心类型
//!
//! - [`Config`]: kill 命令的运行时配置
//! - [`TimeoutConfig`]: 超时配置
//!
//! # 设计原则
//!
//! - 配置一旦创建就不可修改，保证线程安全
//! - 使用 `Option` 表示可选字段，避免使用魔法值
//! - 字段名称清晰表达其用途

use crate::error::{KillError, Result};
use crate::types::{Operation, Signal, StandardSignal, Target};

/// 超时配置
///
/// 当使用 `--timeout` 选项时，先发送初始信号，等待指定的毫秒数后，
/// 如果进程仍然存在，则发送后续信号。
///
/// # 示例
///
/// ```
/// use kill::config::TimeoutConfig;
/// use kill::types::{Signal, StandardSignal};
///
/// let timeout = TimeoutConfig {
///     milliseconds: 5000,
///     signal: Signal::Standard(StandardSignal::SIGKILL),
/// };
/// assert_eq!(timeout.milliseconds, 5000);
/// ```
#[derive(Debug, Clone)]
pub struct TimeoutConfig {
    /// 超时时间（毫秒）
    pub milliseconds: u64,
    /// 超时后发送的信号
    pub signal: Signal,
}

impl TimeoutConfig {
    /// 创建新的超时配置
    ///
    /// # 参数
    ///
    /// * `milliseconds` - 超时时间（毫秒）
    /// * `signal` - 超时后发送的信号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::TimeoutConfig;
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let timeout = TimeoutConfig::new(5000, Signal::Standard(StandardSignal::SIGKILL));
    /// assert_eq!(timeout.milliseconds, 5000);
    /// ```
    pub fn new(milliseconds: u64, signal: Signal) -> Self {
        Self {
            milliseconds,
            signal,
        }
    }
}

/// kill 命令运行时配置
///
/// 该结构体包含了 kill 命令运行所需的所有配置信息，
/// 从命令行参数解析而来。
///
/// # 字段
///
/// - `operation`: 操作类型（发送信号、列出信号等）
/// - `signal`: 要发送的信号（默认为 SIGTERM）
/// - `targets`: 目标进程列表
/// - `verbose`: 是否启用详细输出
/// - `queue_value`: 使用 sigqueue 发送信号时传递的值
/// - `timeout`: 超时配置
/// - `require_handler`: 是否要求信号处理器存在
/// - `all`: 是否不限制按名称查找进程时的 UID
///
/// # 示例
///
/// ```
/// use kill::config::Config;
/// use kill::types::{Operation, Signal, StandardSignal, Target};
///
/// let config = Config::default();
/// assert_eq!(config.operation, Operation::SendSignal);
/// assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
/// assert!(config.targets.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 操作类型
    pub operation: Operation,
    /// 要发送的信号（默认为 SIGTERM）
    pub signal: Signal,
    /// 目标进程列表
    pub targets: Vec<Target>,
    /// 是否启用详细输出
    pub verbose: bool,
    /// 使用 sigqueue 发送信号时传递的值
    pub queue_value: Option<i32>,
    /// 超时配置
    pub timeout: Option<TimeoutConfig>,
    /// 是否要求信号处理器存在
    pub require_handler: bool,
    /// 是否不限制按名称查找进程时的 UID
    pub all: bool,
}

impl Config {
    /// 创建新的配置（使用默认值）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::{Operation, Signal, StandardSignal};
    ///
    /// let config = Config::new();
    /// assert_eq!(config.operation, Operation::SendSignal);
    /// assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    // from_cli() 方法将在任务 2.1 重构 cli.rs 后实现
    // 届时将接收 clap derive 生成的 Cli 结构体作为参数

    /// 检查是否为发送信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    ///
    /// let config = Config::default();
    /// assert!(config.is_send_signal());
    /// ```
    #[inline]
    pub fn is_send_signal(&self) -> bool {
        self.operation.is_send_signal()
    }

    /// 检查是否为列出信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::Operation;
    ///
    /// let mut config = Config::default();
    /// assert!(!config.is_list_signals());
    ///
    /// config.operation = Operation::ListSignals;
    /// assert!(config.is_list_signals());
    /// ```
    #[inline]
    pub fn is_list_signals(&self) -> bool {
        self.operation.is_list_signals()
    }

    /// 检查是否为查询信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::Operation;
    ///
    /// let mut config = Config::default();
    /// assert!(!config.is_query_signal());
    ///
    /// config.operation = Operation::QuerySignal("TERM".to_string());
    /// assert!(config.is_query_signal());
    /// ```
    #[inline]
    pub fn is_query_signal(&self) -> bool {
        self.operation.is_query_signal()
    }

    /// 检查是否为显示 PID 操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::Operation;
    ///
    /// let mut config = Config::default();
    /// assert!(!config.is_show_pid());
    ///
    /// config.operation = Operation::ShowPid;
    /// assert!(config.is_show_pid());
    /// ```
    #[inline]
    pub fn is_show_pid(&self) -> bool {
        self.operation.is_show_pid()
    }

    /// 检查是否有目标进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::Target;
    ///
    /// let mut config = Config::default();
    /// assert!(!config.has_targets());
    ///
    /// config.targets.push(Target::Process(1234));
    /// assert!(config.has_targets());
    /// ```
    #[inline]
    pub fn has_targets(&self) -> bool {
        !self.targets.is_empty()
    }

    /// 验证配置的有效性
    ///
    /// # 返回值
    ///
    /// * `Ok(())` - 配置有效
    /// * `Err(KillError)` - 配置无效
    ///
    /// # 验证规则
    ///
    /// - 列表模式不需要目标进程
    /// - 查询模式不需要目标进程
    /// - 发送模式必须至少有一个目标进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::config::Config;
    /// use kill::types::Target;
    ///
    /// // 无目标的配置无效
    /// let config = Config::default();
    /// assert!(config.validate().is_err());
    ///
    /// // 有目标的配置有效
    /// let mut config = Config::default();
    /// config.targets.push(Target::Process(1234));
    /// assert!(config.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<()> {
        // 列表模式或查询模式不需要目标
        if self.is_list_signals() || self.is_query_signal() {
            return Ok(());
        }

        // 显示 PID 模式需要目标
        // 发送信号模式也需要目标
        if !self.has_targets() {
            return Err(KillError::NotEnoughArguments);
        }

        Ok(())
    }
}

impl Default for Config {
    /// 返回默认配置
    ///
    /// 默认配置：
    /// - 操作类型：发送信号
    /// - 信号：SIGTERM
    /// - 无目标进程
    /// - 详细输出：关闭
    /// - 无队列值
    /// - 无超时
    /// - 不要求信号处理器
    /// - 限制 UID 查找
    fn default() -> Self {
        Self {
            operation: Operation::default(),
            signal: Signal::Standard(StandardSignal::SIGTERM),
            targets: Vec::new(),
            verbose: false,
            queue_value: None,
            timeout: None,
            require_handler: false,
            all: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeout_config_new() {
        let timeout = TimeoutConfig::new(5000, Signal::Standard(StandardSignal::SIGKILL));
        assert_eq!(timeout.milliseconds, 5000);
        assert_eq!(timeout.signal, Signal::Standard(StandardSignal::SIGKILL));
    }

    #[test]
    fn test_timeout_config_clone() {
        let timeout1 = TimeoutConfig::new(5000, Signal::Standard(StandardSignal::SIGKILL));
        let timeout2 = timeout1.clone();
        assert_eq!(timeout1.milliseconds, timeout2.milliseconds);
        assert_eq!(timeout1.signal, timeout2.signal);
    }

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.operation, Operation::SendSignal);
        assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
        assert!(config.targets.is_empty());
        assert!(!config.verbose);
        assert!(config.queue_value.is_none());
        assert!(config.timeout.is_none());
        assert!(!config.require_handler);
        assert!(!config.all);
    }

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert_eq!(config.operation, Operation::SendSignal);
        assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_config_is_send_signal() {
        let config = Config::default();
        assert!(config.is_send_signal());

        let mut config = Config::default();
        config.operation = Operation::ListSignals;
        assert!(!config.is_send_signal());
    }

    #[test]
    fn test_config_is_list_signals() {
        let config = Config::default();
        assert!(!config.is_list_signals());

        let mut config = Config::default();
        config.operation = Operation::ListSignals;
        assert!(config.is_list_signals());

        let mut config = Config::default();
        config.operation = Operation::ListSignalsTable;
        assert!(config.is_list_signals());
    }

    #[test]
    fn test_config_is_query_signal() {
        let config = Config::default();
        assert!(!config.is_query_signal());

        let mut config = Config::default();
        config.operation = Operation::QuerySignal("TERM".to_string());
        assert!(config.is_query_signal());
    }

    #[test]
    fn test_config_is_show_pid() {
        let config = Config::default();
        assert!(!config.is_show_pid());

        let mut config = Config::default();
        config.operation = Operation::ShowPid;
        assert!(config.is_show_pid());
    }

    #[test]
    fn test_config_has_targets() {
        let config = Config::default();
        assert!(!config.has_targets());

        let mut config = Config::default();
        config.targets.push(Target::Process(1234));
        assert!(config.has_targets());
    }

    #[test]
    fn test_config_validate_no_targets() {
        let config = Config::default();
        let result = config.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_config_validate_with_targets() {
        let mut config = Config::default();
        config.targets.push(Target::Process(1234));
        let result = config.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_config_validate_list_mode_no_targets() {
        let mut config = Config::default();
        config.operation = Operation::ListSignals;
        let result = config.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_config_validate_query_mode_no_targets() {
        let mut config = Config::default();
        config.operation = Operation::QuerySignal("TERM".to_string());
        let result = config.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_config_clone() {
        let mut config1 = Config::default();
        config1.targets.push(Target::Process(1234));
        config1.verbose = true;
        config1.queue_value = Some(42);

        let config2 = config1.clone();
        assert_eq!(config1.operation, config2.operation);
        assert_eq!(config1.signal, config2.signal);
        assert_eq!(config1.targets.len(), config2.targets.len());
        assert_eq!(config1.verbose, config2.verbose);
        assert_eq!(config1.queue_value, config2.queue_value);
    }

    #[test]
    fn test_config_with_timeout() {
        let mut config = Config::default();
        config.timeout = Some(TimeoutConfig::new(
            5000,
            Signal::Standard(StandardSignal::SIGKILL),
        ));
        config.targets.push(Target::Process(1234));

        assert!(config.timeout.is_some());
        let timeout = config.timeout.as_ref().unwrap();
        assert_eq!(timeout.milliseconds, 5000);
        assert_eq!(timeout.signal, Signal::Standard(StandardSignal::SIGKILL));
    }

    #[test]
    fn test_config_with_all_options() {
        let mut config = Config::default();
        config.operation = Operation::SendSignal;
        config.signal = Signal::Standard(StandardSignal::SIGKILL);
        config.targets.push(Target::Process(1234));
        config.targets.push(Target::ProcessGroup(5678));
        config.verbose = true;
        config.queue_value = Some(42);
        config.timeout = Some(TimeoutConfig::new(
            5000,
            Signal::Standard(StandardSignal::SIGTERM),
        ));
        config.require_handler = true;
        config.all = true;

        assert!(config.is_send_signal());
        assert_eq!(config.signal.number(), 9);
        assert_eq!(config.targets.len(), 2);
        assert!(config.verbose);
        assert_eq!(config.queue_value, Some(42));
        assert!(config.timeout.is_some());
        assert!(config.require_handler);
        assert!(config.all);
    }
}
