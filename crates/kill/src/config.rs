//! 运行时配置模块
//!
//! 本模块定义了 kill 命令的运行时配置，将命令行参数转换为
//! 结构化的配置对象。
//!
//! # 核心类型
//!
//! - [`Config`] - kill 命令的运行时配置
//! - [`TimeoutConfig`] - 超时配置
//!
//! # 设计原则
//!
//! - 配置一旦创建就不可修改，保证线程安全
//! - 使用 `Option` 表示可选字段，避免使用魔法值
//! - 字段名称清晰表达其用途

use crate::cli::Cli;
use crate::error::{KillError, Result};
use crate::signal::SignalParser;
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

    /// 从命令行参数构建配置
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// * `Ok(Config)` - 成功构建的配置
    /// * `Err(KillError)` - 参数错误
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::cli;
    /// use kill::config::Config;
    ///
    /// let cli_args = cli::parse();
    /// let config = Config::from_cli(&cli_args).unwrap();
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        let parser = SignalParser::new();

        // 0. 验证选项互斥性
        Self::validate_mutual_exclusion(cli)?;

        // 1. 确定操作类型
        let operation = Self::determine_operation(cli);

        // 2. 解析信号（仅在发送信号或显示 PID 模式下需要）
        let signal = if operation.is_send_signal() || operation.is_show_pid() {
            Self::parse_signal(cli, &parser)?
        } else {
            Signal::default()
        };

        // 3. 解析目标（仅在发送信号或显示 PID 模式下需要）
        let targets = if operation.is_send_signal() || operation.is_show_pid() {
            Self::parse_targets(cli)?
        } else {
            Vec::new()
        };

        // 4. 解析队列值
        let queue_value = Self::parse_queue_value(cli)?;

        // 5. 解析超时配置
        let timeout = Self::parse_timeout(cli, &parser)?;

        Ok(Self {
            operation,
            signal,
            targets,
            verbose: cli.verbose,
            queue_value,
            timeout,
            require_handler: cli.require_handler,
            all: cli.all,
        })
    }

    /// 确定操作类型
    fn determine_operation(cli: &Cli) -> Operation {
        if cli.table {
            Operation::ListSignalsTable
        } else if let Some(ref list_opt) = cli.list {
            // -l 选项被使用
            // 如果 -l 有直接参数（如 -l 15 或 -l=15），使用该参数
            if let Some(ref signal) = list_opt {
                Operation::QuerySignal(signal.clone())
            } else if let Some(arg) = cli.args.first() {
                // 如果 -l 没有直接参数，但 args 中有参数，使用第一个参数
                Operation::QuerySignal(arg.clone())
            } else {
                Operation::ListSignals
            }
        } else if cli.pid_only {
            Operation::ShowPid
        } else {
            Operation::SendSignal
        }
    }

    /// 验证选项互斥性
    ///
    /// 检查 --pid 和 --signal 是否同时使用，这在 util-linux kill 中是互斥的
    fn validate_mutual_exclusion(cli: &Cli) -> Result<()> {
        // --pid 和 --signal 是互斥的
        if cli.pid_only && cli.signal.is_some() {
            return Err(KillError::MutuallyExclusive {
                option1: "--pid".to_string(),
                option2: "--signal".to_string(),
            });
        }
        Ok(())
    }

    /// 解析信号
    fn parse_signal(cli: &Cli, parser: &SignalParser) -> Result<Signal> {
        // 优先使用 -s/--signal 选项
        if let Some(ref sig_str) = cli.signal {
            return parser.parse(sig_str).map_err(|_| {
                let valid_signals = parser.get_valid_signals_list();
                KillError::invalid_signal(sig_str, valid_signals)
            });
        }

        // 检查 args 中是否有以 - 开头的信号（如 -9, -TERM）
        // 这需要在解析目标之前处理
        for arg in &cli.args {
            if arg.starts_with('-') && arg.len() > 1 {
                let sig_part = &arg[1..];
                // 尝试解析为信号
                if let Ok(signal) = parser.parse(sig_part) {
                    return Ok(signal);
                }
            }
        }

        // 默认信号为 SIGTERM
        Ok(Signal::Standard(StandardSignal::SIGTERM))
    }

    /// 解析目标
    ///
    /// 如果 `all` 为 true，则不限制 UID 查找进程名称。
    fn parse_targets(cli: &Cli) -> Result<Vec<Target>> {
        let mut targets = Vec::new();
        let parser = SignalParser::new();
        let mut after_double_dash = false;

        for arg in &cli.args {
            // 检查是否遇到 -- 分隔符
            if arg == "--" {
                after_double_dash = true;
                continue;
            }

            // 处理以 - 开头的参数
            if arg.starts_with('-') && arg.len() > 1 {
                let sig_part = &arg[1..];

                // 首先尝试解析为负数 PID（进程组或所有进程）
                if let Ok(pid) = arg.parse::<i32>() {
                    // 成功解析为负数，作为进程组或所有进程处理
                    match Target::parse(pid) {
                        Ok(target) => {
                            targets.push(target);
                            continue;
                        }
                        Err(_) => {
                            return Err(KillError::invalid_pid(arg));
                        }
                    }
                }

                // 如果在 -- 之后，不再尝试解析为信号
                if after_double_dash {
                    // -- 之后的参数应该是 PID，但不是有效的负数
                    return Err(KillError::invalid_pid(arg));
                }

                // 如果不是负数，尝试解析为信号
                if parser.parse(sig_part).is_ok() {
                    // 是有效信号，跳过（信号已在 parse_signal 中处理）
                    continue;
                }

                // 既不是负数 PID 也不是有效信号，报告无效信号错误
                // 与 util-linux kill 行为一致：把 -x 和 --invalid 当作无效信号
                return Err(KillError::invalid_signal_short(sig_part));
            }

            // 尝试解析为 PID（正数或 0）
            if let Ok(pid) = arg.parse::<i32>() {
                match Target::parse(pid) {
                    Ok(target) => targets.push(target),
                    Err(_) => {
                        return Err(KillError::invalid_pid(arg));
                    }
                }
            } else {
                // 进程名称查找 - 直接使用 libproc 库
                let pids = Self::find_processes_by_name(arg, cli.all)?;
                for pid in pids {
                    targets.push(Target::Process(pid));
                }
            }
        }

        Ok(targets)
    }

    /// 按进程名称查找 PID
    ///
    /// 遍历系统中的所有进程，查找名称（comm）匹配的进程。
    ///
    /// # 参数
    ///
    /// * `name` - 要查找的进程名称
    /// * `all` - 是否不限制 UID（true 表示查找所有用户的进程）
    ///
    /// # 返回值
    ///
    /// * `Ok(Vec<i32>)` - 匹配的 PID 列表
    /// * `Err(KillError)` - 查找失败或找不到进程
    fn find_processes_by_name(name: &str, all: bool) -> Result<Vec<i32>> {
        use libproc::{Comm, ProcInfo, Ruid};

        let current_uid = if all {
            None
        } else {
            Some(unsafe { libc::getuid() })
        };

        let mut pids = Vec::new();
        let proc_info = ProcInfo::new();

        // 遍历所有进程
        let processes = proc_info
            .processes()
            .map_err(|e| KillError::Io(std::io::Error::other(e.to_string())))?;

        for process in processes {
            // 获取进程名称
            let comm = match process.get::<Comm>() {
                Ok(c) => c,
                Err(_) => continue, // 无法读取进程名称，跳过
            };

            // 检查名称是否匹配
            if comm != name {
                continue;
            }

            // 如果需要限制 UID，检查进程的 UID
            if let Some(uid) = current_uid {
                let process_uid = match process.get::<Ruid>() {
                    Ok(u) => u,
                    Err(_) => continue, // 无法读取 UID，跳过
                };

                if process_uid != uid {
                    continue;
                }
            }

            pids.push(process.pid());
        }

        if pids.is_empty() {
            return Err(KillError::invalid_pid(name));
        }

        // 按 PID 排序，保证输出顺序一致
        pids.sort_unstable();

        Ok(pids)
    }

    /// 解析队列值
    fn parse_queue_value(cli: &Cli) -> Result<Option<i32>> {
        if let Some(ref value_str) = cli.queue {
            let value: i32 = value_str.parse().map_err(|_| KillError::ArgumentError {
                argument: value_str.clone(),
            })?;
            Ok(Some(value))
        } else {
            Ok(None)
        }
    }

    /// 解析超时配置
    fn parse_timeout(cli: &Cli, parser: &SignalParser) -> Result<Option<TimeoutConfig>> {
        if let Some(ref timeout_args) = cli.timeout {
            if timeout_args.len() >= 2 {
                let milliseconds: u64 =
                    timeout_args[0]
                        .parse()
                        .map_err(|_| KillError::ArgumentError {
                            argument: timeout_args[0].clone(),
                        })?;

                let signal = parser.parse(&timeout_args[1]).map_err(|_| {
                    let valid_signals = parser.get_valid_signals_list();
                    KillError::invalid_signal(&timeout_args[1], valid_signals)
                })?;

                Ok(Some(TimeoutConfig::new(milliseconds, signal)))
            } else {
                Err(KillError::NotEnoughArguments)
            }
        } else {
            Ok(None)
        }
    }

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

        let config = Config {
            operation: Operation::ListSignals,
            ..Default::default()
        };
        assert!(!config.is_send_signal());
    }

    #[test]
    fn test_config_is_list_signals() {
        let config = Config::default();
        assert!(!config.is_list_signals());

        let config = Config {
            operation: Operation::ListSignals,
            ..Default::default()
        };
        assert!(config.is_list_signals());

        let config = Config {
            operation: Operation::ListSignalsTable,
            ..Default::default()
        };
        assert!(config.is_list_signals());
    }

    #[test]
    fn test_config_is_query_signal() {
        let config = Config::default();
        assert!(!config.is_query_signal());

        let config = Config {
            operation: Operation::QuerySignal("TERM".to_string()),
            ..Default::default()
        };
        assert!(config.is_query_signal());
    }

    #[test]
    fn test_config_is_show_pid() {
        let config = Config::default();
        assert!(!config.is_show_pid());

        let config = Config {
            operation: Operation::ShowPid,
            ..Default::default()
        };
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
        let config = Config {
            operation: Operation::ListSignals,
            ..Default::default()
        };
        let result = config.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_config_validate_query_mode_no_targets() {
        let config = Config {
            operation: Operation::QuerySignal("TERM".to_string()),
            ..Default::default()
        };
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
        let config = Config {
            timeout: Some(TimeoutConfig::new(
                5000,
                Signal::Standard(StandardSignal::SIGKILL),
            )),
            targets: vec![Target::Process(1234)],
            ..Default::default()
        };

        assert!(config.timeout.is_some());
        let timeout = config.timeout.as_ref().unwrap();
        assert_eq!(timeout.milliseconds, 5000);
        assert_eq!(timeout.signal, Signal::Standard(StandardSignal::SIGKILL));
    }

    #[test]
    fn test_config_with_all_options() {
        let config = Config {
            operation: Operation::SendSignal,
            signal: Signal::Standard(StandardSignal::SIGKILL),
            targets: vec![Target::Process(1234), Target::ProcessGroup(5678)],
            verbose: true,
            queue_value: Some(42),
            timeout: Some(TimeoutConfig::new(
                5000,
                Signal::Standard(StandardSignal::SIGTERM),
            )),
            require_handler: true,
            all: true,
        };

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
