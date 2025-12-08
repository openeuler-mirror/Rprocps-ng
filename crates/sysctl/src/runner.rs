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
                // 输出错误消息到 stderr
                self.print_error(&self.formatter.format_error(&e));
                e.exit_code()
            }
        }
    }

    /// 显示所有内核参数
    ///
    /// 列出 /proc/sys 下所有可读的内核参数。
    fn run_display_all(&self) -> crate::error::Result<()> {
        // 获取所有参数
        let params = self.collector.list_all_params()?;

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
    /// # 参数
    ///
    /// * `params` - 要读取的参数名列表
    fn run_read(&self, _params: &[String]) -> crate::error::Result<()> {
        // TODO: 在任务 5.4 中实现
        Ok(())
    }

    /// 写入内核参数
    ///
    /// # 参数
    ///
    /// * `params` - 要写入的参数名和值列表
    fn run_write(&self, _params: &[(String, String)]) -> crate::error::Result<()> {
        // TODO: 在任务 5.5 中实现
        Ok(())
    }

    /// 从配置文件加载参数
    ///
    /// # 参数
    ///
    /// * `path` - 配置文件路径，None 表示使用默认路径 /etc/sysctl.conf
    fn run_load_file(&self, _path: Option<&str>) -> crate::error::Result<()> {
        // TODO: 在任务 5.6 中实现
        Ok(())
    }

    /// 从系统目录加载配置
    fn run_load_system(&self) -> crate::error::Result<()> {
        // TODO: 在任务 5.7 中实现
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
        let config = Config::default()
            .with_operation(Operation::LoadSystem);
        let runner = Runner::new(config);
        let exit_code = runner.run();
        
        // LoadSystem 操作应该返回 0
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
}
