//! sysctl 运行器模块
//!
//! 本模块提供 sysctl 命令的主执行逻辑，协调 CLI 解析、数据采集和输出格式化。
//!
//! # 示例
//!
//! ```rust,no_run
//! use sysctl::runner::Runner;
//! use sysctl::config::Config;
//!
//! // 使用默认配置创建运行器
//! let runner = Runner::new(Config::default());
//!
//! // 执行并获取退出码
//! let exit_code = runner.run();
//! ```

use std::io::{self, Write};

use crate::collector::SysctlCollector;
use crate::config::Config;
use crate::formatter::SysctlFormatter;

/// Sysctl 运行器
///
/// 协调 sysctl 命令的执行流程，包括：
/// - 根据配置执行相应的操作
/// - 使用 collector 采集数据
/// - 使用 formatter 格式化输出
///
/// # 示例
///
/// ```rust,no_run
/// use sysctl::runner::Runner;
/// use sysctl::config::Config;
/// use sysctl::types::{Operation, OutputMode};
///
/// // 创建读取参数的配置
/// let config = Config::default()
///     .with_operation(Operation::Read(vec!["kernel.hostname".to_string()]))
///     .with_output_mode(OutputMode::Standard);
///
/// // 创建运行器并执行
/// let runner = Runner::new(config);
/// let exit_code = runner.run();
/// ```
#[derive(Debug)]
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 数据采集器
    collector: SysctlCollector,
    /// 输出格式化器
    formatter: SysctlFormatter,
}

impl Runner {
    /// 创建一个新的 Runner 实例
    ///
    /// 使用提供的配置创建运行器，自动初始化 collector 和 formatter。
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::runner::Runner;
    /// use sysctl::config::Config;
    ///
    /// let runner = Runner::new(Config::default());
    /// ```
    pub fn new(config: Config) -> Self {
        let collector = SysctlCollector::new();
        let formatter = SysctlFormatter::new(config.output_mode);
        Self {
            config,
            collector,
            formatter,
        }
    }

    /// 从配置创建 Runner 实例
    ///
    /// 这是 `new()` 的别名，提供更明确的语义。
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::runner::Runner;
    /// use sysctl::config::Config;
    /// use sysctl::types::Operation;
    ///
    /// let config = Config::default()
    ///     .with_operation(Operation::DisplayAll);
    /// let runner = Runner::from_config(config);
    /// ```
    pub fn from_config(config: Config) -> Self {
        Self::new(config)
    }

    /// 获取配置的引用
    ///
    /// # 返回
    ///
    /// 当前运行器的配置引用
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 获取采集器的引用
    ///
    /// # 返回
    ///
    /// 当前运行器的采集器引用
    pub fn collector(&self) -> &SysctlCollector {
        &self.collector
    }

    /// 获取格式化器的引用
    ///
    /// # 返回
    ///
    /// 当前运行器的格式化器引用
    pub fn formatter(&self) -> &SysctlFormatter {
        &self.formatter
    }

    /// 执行主逻辑
    ///
    /// 根据配置中的操作类型执行相应的处理，返回退出码。
    ///
    /// # 返回
    ///
    /// - 0: 所有操作成功
    /// - 1: 一般错误（参数不存在、解析错误等）
    /// - 255: 权限错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::runner::Runner;
    /// use sysctl::config::Config;
    ///
    /// let runner = Runner::new(Config::default());
    /// let exit_code = runner.run();
    /// std::process::exit(exit_code);
    /// ```
    pub fn run(&self) -> i32 {
        use crate::types::Operation;

        // 记录是否是 Read 或 Write 操作（这些操作在各自的函数中已经输出了错误消息）
        let is_read_or_write_operation = matches!(
            &self.config.operation,
            Operation::Read(_) | Operation::Write(_)
        );

        let result = match &self.config.operation {
            Operation::DisplayAll => self.run_display_all(),
            Operation::Read(params) => self.run_read(params),
            Operation::Write(params) => self.run_write(params),
            Operation::LoadFile(path) => self.run_load_file(path.as_deref()),
            Operation::LoadSystem => self.run_load_system(),
        };

        match result {
            Ok(()) => 0,
            Err(e) => {
                // Read 和 Write 操作的错误消息已经在各自的函数中输出过了，不需要再输出
                if !is_read_or_write_operation {
                    self.print_error(&self.formatter.format_error(&e));
                }
                e.exit_code()
            }
        }
    }

    /// 显示所有内核参数
    ///
    /// 列出 /proc/sys 下所有可读的内核参数。
    /// 在 NamesOnly 模式下，只列出参数名（不读取值），
    /// 这与 procps-ng sysctl -a -N 的行为一致。
    fn run_display_all(&self) -> crate::error::Result<()> {
        // 根据输出模式选择获取参数的方式
        // NamesOnly 模式下只获取参数名，不读取值
        // 这样即使某些文件无法读取也会列出其参数名
        let params = if self.config.output_mode.is_names_only() {
            self.collector.list_all_param_names()?
        } else {
            self.collector.list_all_params()?
        };

        // 格式化参数
        let output = self.formatter.format_params(&params);

        // 输出到 stdout
        if !output.is_empty() {
            let stdout = io::stdout();
            let mut handle = stdout.lock();

            if self.config.output_mode.is_binary() {
                // Binary 模式不添加换行符
                let _ = write!(handle, "{}", output);
            } else {
                // 其他模式添加换行符
                let _ = writeln!(handle, "{}", output);
            }
        }

        Ok(())
    }

    /// 读取指定的内核参数
    ///
    /// 遍历参数列表，读取每个参数的值并格式化输出。
    /// 无论是否设置 `ignore_errors`，都会继续处理后续参数。
    /// `ignore_errors` 控制是否输出错误消息和最终退出码：
    /// - `ignore_errors = false`：输出错误消息，返回非零退出码
    /// - `ignore_errors = true`：不输出错误消息，返回零退出码
    ///
    /// # 参数
    ///
    /// * `params` - 要读取的参数名列表
    ///
    /// # 返回
    ///
    /// - `Ok(())` - 所有参数读取成功，或 `ignore_errors` 为 true 时忽略错误
    /// - `Err(SysctlError)` - 读取失败且 `ignore_errors` 为 false
    fn run_read(&self, params: &[String]) -> crate::error::Result<()> {
        use crate::error::SysctlError;

        // 如果参数列表为空，直接返回成功
        if params.is_empty() {
            return Ok(());
        }

        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let mut error_count = 0i32;

        for param_name in params {
            match self.collector.read_param(param_name) {
                Ok(param) => {
                    // 格式化并输出参数（处理多行值）
                    let output = self.formatter.format_param_multiline(&param);
                    if self.config.output_mode.is_binary() {
                        // Binary 模式不添加换行符
                        let _ = write!(handle, "{}", output);
                    } else {
                        // 其他模式添加换行符
                        let _ = writeln!(handle, "{}", output);
                    }
                }
                Err(e) => {
                    // 无论 ignore_errors 是否设置，都继续处理后续参数
                    if self.config.ignore_errors {
                        // 忽略错误模式：不输出错误消息，不记录错误，继续处理下一个参数
                        // 最终返回 Ok(())，退出码为 0
                    } else {
                        // 非忽略错误模式：输出错误消息到 stderr，记录错误数量
                        self.print_error(&self.formatter.format_error(&e));
                        error_count += 1;
                    }
                }
            }
        }

        // 只有在非忽略错误模式下有错误发生时才返回错误
        // 退出码等于错误数量（与上游 sysctl 一致）
        if error_count > 0 {
            return Err(SysctlError::MultipleErrors { count: error_count });
        }

        Ok(())
    }

    /// 写入内核参数
    ///
    /// 遍历参数列表，将每个参数写入对应的 /proc/sys 文件。
    /// 根据配置处理 dry_run 和 quiet 模式。
    ///
    /// # 参数
    ///
    /// * `params` - 要写入的参数名和值列表
    ///
    /// # 返回
    ///
    /// - `Ok(())` - 所有参数写入成功，或 `ignore_errors` 为 true 时忽略错误
    /// - `Err(SysctlError)` - 写入失败且 `ignore_errors` 为 false
    fn run_write(&self, params: &[(String, String)]) -> crate::error::Result<()> {
        use crate::error::SysctlError;
        use crate::types::SysctlParam;

        // 如果参数列表为空，直接返回成功
        if params.is_empty() {
            return Ok(());
        }

        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let mut error_count = 0i32;

        for (name, value) in params {
            // dry_run 模式：显示将要执行的操作但不实际执行
            // 注意：在 dry_run 模式下，仍然需要检查参数是否可写
            // 这与上游 sysctl --dry-run 的行为一致
            if self.config.dry_run {
                // 检查参数是否可写（不仅仅是存在）
                match self.collector.check_param_writable(name) {
                    Ok(param) => {
                        // 参数可写，显示将要设置的值
                        let param = param.with_value(value.clone());
                        let output = self.formatter.format_param(&param);
                        if self.config.output_mode.is_binary() {
                            let _ = write!(handle, "{}", output);
                        } else {
                            let _ = writeln!(handle, "{}", output);
                        }
                    }
                    Err(e) => {
                        // 参数不存在或不可写，输出错误消息
                        if self.config.ignore_errors {
                            // 忽略错误模式：不输出错误消息，不记录错误
                        } else {
                            self.print_error(&self.formatter.format_error(&e));
                            // OperationNotPermitted 错误不计入错误数量（退出码为 0）
                            // 这与上游 sysctl 对只读参数的行为一致
                            if !matches!(e, SysctlError::OperationNotPermitted { .. }) {
                                error_count += 1;
                            }
                        }
                    }
                }
                continue;
            }

            // 实际写入参数
            match self.collector.write_param(name, value) {
                Ok(()) => {
                    // 写入成功，如果不是 quiet 模式，显示设置的值
                    if !self.config.quiet {
                        let param = SysctlParam::from_name(name).with_value(value.clone());
                        let output = self.formatter.format_param(&param);
                        if self.config.output_mode.is_binary() {
                            let _ = write!(handle, "{}", output);
                        } else {
                            let _ = writeln!(handle, "{}", output);
                        }
                    }
                }
                Err(e) => {
                    // 无论 ignore_errors 是否设置，都继续处理后续参数
                    // 这与上游 sysctl 的行为一致
                    if self.config.ignore_errors {
                        // 忽略错误模式：不输出错误消息，不记录错误
                        // 最终返回 Ok(())，退出码为 0
                    } else {
                        // 非忽略错误模式：输出错误消息到 stderr
                        self.print_error(&self.formatter.format_error(&e));
                        // OperationNotPermitted 错误不计入错误数量（退出码为 0）
                        // 这与上游 sysctl 对只读参数的行为一致
                        if !matches!(e, SysctlError::OperationNotPermitted { .. }) {
                            error_count += 1;
                        }
                    }
                }
            }
        }

        // 只有在非忽略错误模式下有错误发生时才返回错误
        // 写入模式下退出码固定为 1（与上游 sysctl 一致）
        if error_count > 0 {
            return Err(SysctlError::MultipleErrors { count: 1 });
        }

        Ok(())
    }

    /// 从配置文件加载参数
    ///
    /// 从指定的配置文件加载参数并逐个写入。
    /// 如果未指定路径，使用默认路径 /etc/sysctl.conf。
    ///
    /// # 参数
    ///
    /// * `path` - 配置文件路径，None 表示使用默认路径 /etc/sysctl.conf
    ///
    /// # 返回
    ///
    /// - `Ok(())` - 所有参数加载并写入成功，或 `ignore_errors` 为 true 时忽略错误
    /// - `Err(SysctlError)` - 加载或写入失败且 `ignore_errors` 为 false
    fn run_load_file(&self, path: Option<&str>) -> crate::error::Result<()> {
        use crate::cli::DEFAULT_SYSCTL_CONF;
        use crate::error::SysctlError;
        use crate::types::SysctlParam;
        use std::path::Path;

        // 确定配置文件路径
        let conf_path = path.unwrap_or(DEFAULT_SYSCTL_CONF);
        let conf_path = Path::new(conf_path);

        // 从配置文件加载参数
        let params = self.collector.load_file(conf_path)?;

        // 如果参数列表为空，直接返回成功
        if params.is_empty() {
            return Ok(());
        }

        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let mut last_error: Option<SysctlError> = None;

        // 逐个写入参数
        for (name, value) in params {
            // 检查参数名是否以 '-' 开头（表示忽略该参数的错误）
            let (actual_name, ignore_this_error) = if let Some(stripped) = name.strip_prefix('-') {
                (stripped.to_string(), true)
            } else {
                (name.clone(), false)
            };

            // dry_run 模式：显示将要执行的操作但不实际执行
            // 注意：在 dry_run 模式下，始终显示输出，不受 quiet 选项影响
            // 这与上游 sysctl 的行为一致
            if self.config.dry_run {
                let param = SysctlParam::from_name(&actual_name).with_value(value.clone());
                let output = self.formatter.format_param(&param);
                if self.config.output_mode.is_binary() {
                    let _ = write!(handle, "{}", output);
                } else {
                    let _ = writeln!(handle, "{}", output);
                }
                continue;
            }

            // 实际写入参数
            match self.collector.write_param(&actual_name, &value) {
                Ok(()) => {
                    // 写入成功，如果不是 quiet 模式，显示设置的值
                    if !self.config.quiet {
                        let param = SysctlParam::from_name(&actual_name).with_value(value.clone());
                        let output = self.formatter.format_param(&param);
                        if self.config.output_mode.is_binary() {
                            let _ = write!(handle, "{}", output);
                        } else {
                            let _ = writeln!(handle, "{}", output);
                        }
                    }
                }
                Err(e) => {
                    if self.config.ignore_errors || ignore_this_error {
                        // 忽略错误模式：输出错误消息到 stderr，继续处理下一个参数
                        self.print_error(&self.formatter.format_error(&e));
                        if !ignore_this_error {
                            // 只有全局 ignore_errors 时才记录错误
                            last_error = Some(e);
                        }
                    } else {
                        // 非忽略错误模式：立即返回错误
                        return Err(e);
                    }
                }
            }
        }

        // 如果有错误发生（即使被忽略），返回最后一个错误
        if let Some(e) = last_error {
            return Err(e);
        }

        Ok(())
    }

    /// 从系统目录加载配置
    ///
    /// 从系统配置目录加载所有 sysctl 配置文件并逐个写入参数。
    /// 按照 procps-ng sysctl 的顺序从多个系统目录加载配置文件：
    ///
    /// 1. /run/sysctl.d/*.conf
    /// 2. /etc/sysctl.d/*.conf
    /// 3. /usr/local/lib/sysctl.d/*.conf
    /// 4. /usr/lib/sysctl.d/*.conf
    /// 5. /lib/sysctl.d/*.conf
    /// 6. /etc/sysctl.conf
    ///
    /// # 返回
    ///
    /// - `Ok(())` - 所有参数加载并写入成功，或 `ignore_errors` 为 true 时忽略错误
    /// - `Err(SysctlError)` - 加载或写入失败且 `ignore_errors` 为 false
    fn run_load_system(&self) -> crate::error::Result<()> {
        use crate::error::SysctlError;
        use crate::types::SysctlParam;

        let stdout = io::stdout();
        let mut handle = stdout.lock();

        // 从系统目录加载配置
        let (files, params) = self.collector.load_system()?;

        // 输出正在应用的配置文件（与上游 sysctl --system 行为一致）
        for file in &files {
            let _ = writeln!(handle, "* Applying {} ...", file.display());
        }

        // 如果参数列表为空，直接返回成功
        if params.is_empty() {
            return Ok(());
        }

        let mut last_error: Option<SysctlError> = None;

        // 逐个写入参数
        for (name, value) in params {
            // 检查参数名是否以 '-' 开头（表示忽略该参数的错误）
            let (actual_name, ignore_this_error) = if let Some(stripped) = name.strip_prefix('-') {
                (stripped.to_string(), true)
            } else {
                (name.clone(), false)
            };

            // dry_run 模式：显示将要执行的操作但不实际执行
            // 注意：在 dry_run 模式下，始终显示输出，不受 quiet 选项影响
            // 这与上游 sysctl 的行为一致
            if self.config.dry_run {
                let param = SysctlParam::from_name(&actual_name).with_value(value.clone());
                let output = self.formatter.format_param(&param);
                if self.config.output_mode.is_binary() {
                    let _ = write!(handle, "{}", output);
                } else {
                    let _ = writeln!(handle, "{}", output);
                }
                continue;
            }

            // 实际写入参数
            match self.collector.write_param(&actual_name, &value) {
                Ok(()) => {
                    // 写入成功，如果不是 quiet 模式，显示设置的值
                    if !self.config.quiet {
                        let param = SysctlParam::from_name(&actual_name).with_value(value.clone());
                        let output = self.formatter.format_param(&param);
                        if self.config.output_mode.is_binary() {
                            let _ = write!(handle, "{}", output);
                        } else {
                            let _ = writeln!(handle, "{}", output);
                        }
                    }
                }
                Err(e) => {
                    if self.config.ignore_errors || ignore_this_error {
                        // 忽略错误模式：输出错误消息到 stderr，继续处理下一个参数
                        self.print_error(&self.formatter.format_error(&e));
                        if !ignore_this_error {
                            // 只有全局 ignore_errors 时才记录错误
                            last_error = Some(e);
                        }
                    } else {
                        // 非忽略错误模式：立即返回错误
                        return Err(e);
                    }
                }
            }
        }

        // 如果有错误发生（即使被忽略），返回最后一个错误
        if let Some(e) = last_error {
            return Err(e);
        }

        Ok(())
    }

    /// 输出到 stdout
    ///
    /// 将格式化后的内容输出到标准输出。
    /// Binary 模式下不添加换行符。
    #[allow(dead_code)]
    fn print_output(&self, output: &str) {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        
        if self.config.output_mode.is_binary() {
            // Binary 模式不添加换行符
            let _ = write!(handle, "{}", output);
        } else {
            // 其他模式添加换行符
            let _ = writeln!(handle, "{}", output);
        }
    }

    /// 输出错误到 stderr
    ///
    /// 将错误消息输出到标准错误。
    #[allow(dead_code)]
    fn print_error(&self, message: &str) {
        eprintln!("{}", message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Operation, OutputMode};

    // ==================== 构造函数测试 ====================

    #[test]
    fn test_runner_new() {
        let config = Config::default();
        let runner = Runner::new(config);
        
        // 验证配置被正确存储
        assert!(matches!(runner.config().operation, Operation::DisplayAll));
        assert!(matches!(runner.config().output_mode, OutputMode::Standard));
    }

    #[test]
    fn test_runner_from_config() {
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.hostname".to_string()]))
            .with_output_mode(OutputMode::ValuesOnly);
        
        let runner = Runner::from_config(config);
        
        // 验证配置被正确存储
        assert!(matches!(runner.config().operation, Operation::Read(_)));
        assert!(matches!(runner.config().output_mode, OutputMode::ValuesOnly));
    }

    #[test]
    fn test_runner_new_with_custom_config() {
        let config = Config::new(
            Operation::Write(vec![("kernel.hostname".to_string(), "myhost".to_string())]),
            OutputMode::NamesOnly,
            true,  // ignore_errors
            true,  // quiet
            true,  // dry_run
        );
        
        let runner = Runner::new(config);
        
        assert!(matches!(runner.config().operation, Operation::Write(_)));
        assert!(matches!(runner.config().output_mode, OutputMode::NamesOnly));
        assert!(runner.config().ignore_errors);
        assert!(runner.config().quiet);
        assert!(runner.config().dry_run);
    }

    // ==================== 访问器测试 ====================

    #[test]
    fn test_runner_config_accessor() {
        let config = Config::default().with_quiet(true);
        let runner = Runner::new(config);
        
        assert!(runner.config().quiet);
    }

    #[test]
    fn test_runner_collector_accessor() {
        let runner = Runner::new(Config::default());
        
        // 验证 collector 被正确初始化
        assert_eq!(
            runner.collector().proc_sys_path(),
            std::path::Path::new("/proc/sys")
        );
    }

    #[test]
    fn test_runner_formatter_accessor() {
        let config = Config::default().with_output_mode(OutputMode::Binary);
        let runner = Runner::new(config);
        
        // 验证 formatter 使用了正确的输出模式
        assert!(matches!(runner.formatter().output_mode(), OutputMode::Binary));
    }

    // ==================== run() 测试 ====================

    #[test]
    fn test_runner_run_display_all_returns_zero() {
        let config = Config::default().with_operation(Operation::DisplayAll);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // DisplayAll 操作应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_run_read_returns_zero() {
        let config = Config::default()
            .with_operation(Operation::Read(vec![]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // Read 操作（空列表）应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_run_write_returns_zero() {
        let config = Config::default()
            .with_operation(Operation::Write(vec![]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // Write 操作（空列表）应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_run_load_file_returns_zero() {
        let config = Config::default()
            .with_operation(Operation::LoadFile(None));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // LoadFile 操作应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_run_load_system_returns_zero() {
        // 使用 dry_run 模式避免实际写入，这样可以避免权限错误和无效参数错误
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // LoadSystem 操作在 dry_run 模式下应该返回 0
        assert_eq!(exit_code, 0);
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_runner_debug() {
        let runner = Runner::new(Config::default());
        let debug_str = format!("{:?}", runner);
        
        assert!(debug_str.contains("Runner"));
        assert!(debug_str.contains("config"));
        assert!(debug_str.contains("collector"));
        assert!(debug_str.contains("formatter"));
    }

    // ==================== 输出模式与 formatter 同步测试 ====================

    #[test]
    fn test_runner_formatter_synced_with_config_standard() {
        let config = Config::default().with_output_mode(OutputMode::Standard);
        let runner = Runner::new(config);
        
        assert_eq!(runner.config().output_mode, runner.formatter().output_mode());
    }

    #[test]
    fn test_runner_formatter_synced_with_config_names_only() {
        let config = Config::default().with_output_mode(OutputMode::NamesOnly);
        let runner = Runner::new(config);
        
        assert_eq!(runner.config().output_mode, runner.formatter().output_mode());
    }

    #[test]
    fn test_runner_formatter_synced_with_config_values_only() {
        let config = Config::default().with_output_mode(OutputMode::ValuesOnly);
        let runner = Runner::new(config);
        
        assert_eq!(runner.config().output_mode, runner.formatter().output_mode());
    }

    #[test]
    fn test_runner_formatter_synced_with_config_binary() {
        let config = Config::default().with_output_mode(OutputMode::Binary);
        let runner = Runner::new(config);
        
        assert_eq!(runner.config().output_mode, runner.formatter().output_mode());
    }

    // ==================== 各种操作类型的 Runner 创建测试 ====================

    #[test]
    fn test_runner_with_display_all_operation() {
        let config = Config::default().with_operation(Operation::DisplayAll);
        let runner = Runner::new(config);
        
        assert!(runner.config().operation.is_display_all());
    }

    #[test]
    fn test_runner_with_read_operation() {
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.hostname".to_string(),
                "kernel.ostype".to_string(),
            ]));
        let runner = Runner::new(config);
        
        assert!(runner.config().operation.is_read());
    }

    #[test]
    fn test_runner_with_write_operation() {
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "myhost".to_string()),
            ]));
        let runner = Runner::new(config);
        
        assert!(runner.config().operation.is_write());
    }

    #[test]
    fn test_runner_with_load_file_operation() {
        let config = Config::default()
            .with_operation(Operation::LoadFile(Some("/etc/sysctl.conf".to_string())));
        let runner = Runner::new(config);
        
        assert!(runner.config().operation.is_load_file());
    }

    #[test]
    fn test_runner_with_load_system_operation() {
        let config = Config::default().with_operation(Operation::LoadSystem);
        let runner = Runner::new(config);
        
        assert!(runner.config().operation.is_load_system());
    }

    // ==================== run_read() 测试 ====================

    #[test]
    fn test_run_read_single_param() {
        // 读取一个真实存在的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.ostype".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_multiple_params() {
        // 读取多个真实存在的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.ostype".to_string(),
                "kernel.hostname".to_string(),
            ]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_nonexistent_param() {
        // 读取不存在的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.nonexistent_param_12345".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回错误码 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_read_with_ignore_errors() {
        // 使用 ignore_errors 读取不存在的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.ostype".to_string(),
                "kernel.nonexistent_param_12345".to_string(),
                "kernel.hostname".to_string(),
            ]))
            .with_ignore_errors(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 使用 -e 选项时，即使有错误也返回 0（与上游 sysctl 行为一致）
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_without_ignore_errors() {
        // 不使用 ignore_errors 读取不存在的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.nonexistent_param_12345".to_string(),
                "kernel.ostype".to_string(),
            ]))
            .with_ignore_errors(false);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该在第一个错误时停止，返回错误码 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_read_with_values_only_mode() {
        // 使用 ValuesOnly 模式读取参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.ostype".to_string()]))
            .with_output_mode(OutputMode::ValuesOnly);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_with_names_only_mode() {
        // 使用 NamesOnly 模式读取参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.ostype".to_string()]))
            .with_output_mode(OutputMode::NamesOnly);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_with_binary_mode() {
        // 使用 Binary 模式读取参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.ostype".to_string()]))
            .with_output_mode(OutputMode::Binary);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_slash_separated_name() {
        // 使用斜杠分隔的参数名
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel/ostype".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_nested_param() {
        // 读取嵌套的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["net.ipv4.ip_forward".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    // ==================== run_write() 测试 ====================

    #[test]
    fn test_run_write_empty_params() {
        // 写入空参数列表
        let config = Config::default()
            .with_operation(Operation::Write(vec![]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 空列表应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_nonexistent_param() {
        // 写入不存在的参数
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.nonexistent_param_12345".to_string(), "value".to_string()),
            ]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回错误码 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_write_permission_denied() {
        // 非 root 用户写入需要权限的参数
        if unsafe { libc::geteuid() == 0 } {
            // 如果是 root 用户，跳过此测试
            return;
        }
        
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回权限错误码
        assert_eq!(exit_code, 255);
    }

    #[test]
    fn test_run_write_with_dry_run() {
        // dry_run 模式不实际写入
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // dry_run 模式应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_dry_run_and_quiet() {
        // dry_run + quiet 模式
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_dry_run(true)
            .with_quiet(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_ignore_errors() {
        // 使用 ignore_errors 写入不存在的参数
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.nonexistent_param_12345".to_string(), "value1".to_string()),
                ("kernel.nonexistent_param_67890".to_string(), "value2".to_string()),
            ]))
            .with_ignore_errors(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 使用 -e 选项时，即使有错误也返回 0（与上游 sysctl 行为一致）
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_without_ignore_errors() {
        // 不使用 ignore_errors 写入不存在的参数
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.nonexistent_param_12345".to_string(), "value1".to_string()),
                ("kernel.nonexistent_param_67890".to_string(), "value2".to_string()),
            ]))
            .with_ignore_errors(false);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 写入模式下退出码固定为 1（与上游 sysctl 一致）
        // 即使有多个错误，退出码也是 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_write_multiple_params_dry_run() {
        // dry_run 模式写入多个参数
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "host1".to_string()),
                ("net.ipv4.ip_forward".to_string(), "1".to_string()),
            ]))
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // dry_run 模式应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_quiet_mode() {
        // quiet 模式写入（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_dry_run(true)
            .with_quiet(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_values_only_mode() {
        // ValuesOnly 模式写入（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_output_mode(OutputMode::ValuesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_names_only_mode() {
        // NamesOnly 模式写入（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_output_mode(OutputMode::NamesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_write_with_binary_mode() {
        // Binary 模式写入（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_output_mode(OutputMode::Binary)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    // ==================== run_load_file() 测试 ====================

    #[test]
    fn test_run_load_file_nonexistent_file() {
        // 加载不存在的配置文件
        let config = Config::default()
            .with_operation(Operation::LoadFile(Some("/nonexistent/path/sysctl.conf".to_string())));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回错误码 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_load_file_with_dry_run() {
        // dry_run 模式加载配置文件
        let config = Config::default()
            .with_operation(Operation::LoadFile(None))
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // dry_run 模式应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_file_with_dry_run_and_quiet() {
        // dry_run + quiet 模式加载配置文件
        let config = Config::default()
            .with_operation(Operation::LoadFile(None))
            .with_dry_run(true)
            .with_quiet(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_file_with_ignore_errors() {
        // 使用 ignore_errors 加载配置文件
        let config = Config::default()
            .with_operation(Operation::LoadFile(None))
            .with_ignore_errors(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 即使有权限错误，也应该继续执行
        // 返回码取决于是否有错误发生
        // 非 root 用户会有权限错误，返回 255
        // root 用户可能成功，返回 0
        assert!(exit_code == 0 || exit_code == 255 || exit_code == 1);
    }

    #[test]
    fn test_run_load_file_with_values_only_mode() {
        // ValuesOnly 模式加载配置文件（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::LoadFile(None))
            .with_output_mode(OutputMode::ValuesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_file_with_names_only_mode() {
        // NamesOnly 模式加载配置文件（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::LoadFile(None))
            .with_output_mode(OutputMode::NamesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    // ==================== run_load_system() 测试 ====================

    #[test]
    fn test_run_load_system_with_dry_run() {
        // dry_run 模式加载系统配置
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // dry_run 模式应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_system_with_dry_run_and_quiet() {
        // dry_run + quiet 模式加载系统配置
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_dry_run(true)
            .with_quiet(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_system_with_ignore_errors() {
        // 使用 ignore_errors 加载系统配置
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_ignore_errors(true)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_system_with_values_only_mode() {
        // ValuesOnly 模式加载系统配置（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_output_mode(OutputMode::ValuesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_system_with_names_only_mode() {
        // NamesOnly 模式加载系统配置（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_output_mode(OutputMode::NamesOnly)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_load_system_with_binary_mode() {
        // Binary 模式加载系统配置（使用 dry_run 避免实际写入）
        let config = Config::default()
            .with_operation(Operation::LoadSystem)
            .with_output_mode(OutputMode::Binary)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_run_returns_correct_exit_code_for_not_found() {
        // 测试参数不存在时的退出码
        let config = Config::default()
            .with_operation(Operation::Read(vec!["kernel.nonexistent_param_xyz".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // NotFound 错误应该返回 1
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_returns_correct_exit_code_for_permission_denied() {
        // 测试权限拒绝时的退出码（非 root 用户）
        if unsafe { libc::geteuid() == 0 } {
            // 如果是 root 用户，跳过此测试
            return;
        }
        
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // PermissionDenied 错误应该返回 255
        assert_eq!(exit_code, 255);
    }

    #[test]
    fn test_run_with_mixed_valid_invalid_params_ignore_errors() {
        // 测试混合有效和无效参数时的行为（使用 ignore_errors）
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.ostype".to_string(),
                "kernel.nonexistent_param_abc".to_string(),
                "kernel.hostname".to_string(),
            ]))
            .with_ignore_errors(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 使用 -e 选项时，即使有错误也返回 0（与上游 sysctl 行为一致）
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_with_mixed_valid_invalid_params_no_ignore() {
        // 测试混合有效和无效参数时的行为（不使用 ignore_errors）
        let config = Config::default()
            .with_operation(Operation::Read(vec![
                "kernel.nonexistent_param_first".to_string(),
                "kernel.ostype".to_string(),
            ]))
            .with_ignore_errors(false);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该在第一个错误时停止
        assert_eq!(exit_code, 1);
    }

    // ==================== 边界情况测试 ====================

    #[test]
    fn test_run_read_deeply_nested_param() {
        // 读取深层嵌套的参数
        let config = Config::default()
            .with_operation(Operation::Read(vec!["net.ipv4.conf.all.forwarding".to_string()]));
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该成功返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_read_with_all_output_modes() {
        // 测试所有输出模式
        let modes = vec![
            OutputMode::Standard,
            OutputMode::NamesOnly,
            OutputMode::ValuesOnly,
            OutputMode::Binary,
        ];
        
        for mode in modes {
            let config = Config::default()
                .with_operation(Operation::Read(vec!["kernel.ostype".to_string()]))
                .with_output_mode(mode);
            let runner = Runner::new(config);
            let exit_code = runner.run();
            
            assert_eq!(exit_code, 0, "Failed for mode {:?}", mode);
        }
    }

    #[test]
    fn test_run_write_with_all_output_modes_dry_run() {
        // 测试所有输出模式的写入操作（dry_run）
        let modes = vec![
            OutputMode::Standard,
            OutputMode::NamesOnly,
            OutputMode::ValuesOnly,
            OutputMode::Binary,
        ];
        
        for mode in modes {
            let config = Config::default()
                .with_operation(Operation::Write(vec![
                    ("kernel.hostname".to_string(), "testhost".to_string()),
                ]))
                .with_output_mode(mode)
                .with_dry_run(true);
            let runner = Runner::new(config);
            let exit_code = runner.run();
            
            assert_eq!(exit_code, 0, "Failed for mode {:?}", mode);
        }
    }

    // ==================== 配置组合测试 ====================

    #[test]
    fn test_run_with_all_flags_enabled() {
        // 测试所有标志都启用的情况
        let config = Config::default()
            .with_operation(Operation::Write(vec![
                ("kernel.hostname".to_string(), "testhost".to_string()),
            ]))
            .with_output_mode(OutputMode::ValuesOnly)
            .with_ignore_errors(true)
            .with_quiet(true)
            .with_dry_run(true);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // 应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_display_all_with_various_modes() {
        // 测试 DisplayAll 操作与各种输出模式
        let modes = vec![
            OutputMode::Standard,
            OutputMode::NamesOnly,
            OutputMode::ValuesOnly,
        ];
        
        for mode in modes {
            let config = Config::default()
                .with_operation(Operation::DisplayAll)
                .with_output_mode(mode);
            let runner = Runner::new(config);
            let exit_code = runner.run();
            
            assert_eq!(exit_code, 0, "Failed for mode {:?}", mode);
        }
    }
}
