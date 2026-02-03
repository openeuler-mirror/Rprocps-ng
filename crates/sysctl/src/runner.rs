//! sysctl 运行器模块
//!
//! 本模块提供 `Runner` 结构，协调各模块执行 sysctl 的主逻辑。
//!
//! # 示例
//!
//! ```rust,no_run
//! use sysctl::config::Config;
//! use sysctl::runner::Runner;
//!
//! // 创建配置
//! let config = Config::default();
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

use std::io::{self, Write};
use std::path::Path;

use crate::collector::SysctlCollector;
use crate::config::Config;
use crate::error::{Result, SysctlError};
use crate::formatter::SysctlFormatter;
use crate::types::{Operation, SysctlParam};

/// Sysctl 运行器
///
/// 协调各模块执行 sysctl 的主逻辑：
/// - 根据配置执行相应的操作
/// - 使用 collector 采集数据
/// - 使用 formatter 格式化输出
/// - 返回与上游一致的退出码
///
/// # 示例
///
/// ```rust,no_run
/// use sysctl::config::Config;
/// use sysctl::runner::Runner;
///
/// let config = Config::default();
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
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::config::Config;
    /// use sysctl::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
    pub fn new(config: Config) -> Self {
        let mut collector = SysctlCollector::new();
        collector.set_include_deprecated(config.include_deprecated);
        let formatter = SysctlFormatter::new(config.output_mode);

        Self {
            config,
            collector,
            formatter,
        }
    }

    /// 执行主逻辑
    ///
    /// 根据配置的操作类型执行相应的操作，并返回退出码。
    ///
    /// # 返回
    ///
    /// - `0` - 成功
    /// - `1` - 失败
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::config::Config;
    /// use sysctl::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// let exit_code = runner.run();
    /// std::process::exit(exit_code);
    /// ```
    pub fn run(&self) -> i32 {
        let result = match &self.config.operation {
            Operation::DisplayAll => self.list_all(),
            Operation::Read(keys) => self.get_variables(keys),
            Operation::Write(assignments) => self.set_variables_from_tuples(assignments),
            Operation::LoadFile(files) => self.load_files(files),
            Operation::LoadSystem => self.load_system(),
        };

        match result {
            Ok(()) => 0,
            Err(e) => {
                // 如果是 NotFound、Parse 或 UnknownKey 错误且 key/message 为空，
                // 说明错误已经在循环中输出过了，不需要再次输出错误消息
                let should_print = match &e {
                    SysctlError::NotFound { key } => !key.is_empty(),
                    SysctlError::Parse { message } => !message.is_empty(),
                    SysctlError::UnknownKey { key } => !key.is_empty(),
                    // MultipleErrors 在 quiet 模式下不输出汇总信息
                    // 与原生 sysctl 行为一致：quiet 模式下只输出各个错误，不输出汇总
                    SysctlError::MultipleErrors { .. } => !self.config.quiet,
                    _ => true,
                };

                if should_print {
                    eprintln!("{}", self.formatter.format_error(&e));
                }
                e.exit_code()
            }
        }
    }

    /// 列出所有内核参数
    ///
    /// 执行 `sysctl -a` 操作，列出所有可读的内核参数。
    fn list_all(&self) -> Result<()> {
        let mut params = if self.config.output_mode.is_names_only() {
            // NamesOnly 模式下不读取值，只列出参数名
            self.collector.list_all_param_names()?
        } else {
            // 其他模式下读取参数值
            self.collector.list_all_params()?
        };

        // 如果指定了 pattern，使用正则表达式过滤参数
        if let Some(pattern) = &self.config.pattern {
            let regex = regex::Regex::new(pattern)?;
            params.retain(|param| regex.is_match(&param.name));
        }

        // 格式化并输出
        self.output_params(&params)?;

        Ok(())
    }

    /// 获取指定参数的值
    ///
    /// 执行 `sysctl <key>` 操作，读取指定参数的值。
    fn get_variables(&self, keys: &[String]) -> Result<()> {
        let mut error_count = 0;
        let mut first_error: Option<SysctlError> = None;

        for key in keys {
            match self.collector.read_param(key) {
                Ok(param) => {
                    // 立即输出成功读取的参数（保持命令行参数顺序）
                    if let Err(e) = self.output_param(&param) {
                        eprintln!("{}", self.formatter.format_error(&e));
                        error_count += 1;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
                Err(e) => {
                    if self.config.ignore_errors {
                        // 忽略错误模式：静默跳过错误，不输出任何信息
                        // 与原生 sysctl -e 行为一致
                    } else {
                        // 严格模式：输出错误但继续处理后续参数
                        // 与原生 sysctl 行为一致
                        eprintln!("{}", self.formatter.format_error(&e));
                        error_count += 1;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            }
        }

        // 如果有错误且不是忽略错误模式，返回错误
        if error_count > 0 {
            if error_count == 1 {
                // 单个错误：返回第一个错误（保持其退出码）
                // 但使用空 key/message 避免重复输出错误消息
                if let Some(err) = first_error {
                    match err {
                        SysctlError::Parse { .. } => Err(SysctlError::Parse {
                            message: String::new(),
                        }),
                        SysctlError::UnknownKey { .. } => Err(SysctlError::UnknownKey {
                            key: String::new(),
                        }),
                        _ => Err(SysctlError::NotFound { key: String::new() }),
                    }
                } else {
                    Err(SysctlError::NotFound { key: String::new() })
                }
            } else {
                // 多个错误：返回 MultipleErrors，退出码为错误数量
                Err(SysctlError::MultipleErrors { count: error_count })
            }
        } else {
            Ok(())
        }
    }

    /// 设置参数值
    ///
    /// 执行 `sysctl -w <key>=<value>` 操作，设置指定参数的值。
    fn set_variables_from_tuples(&self, assignments: &[(String, String)]) -> Result<()> {
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;

        for (key, value) in assignments {
            // 执行写入操作
            match self.set_variable(key, value) {
                Ok(()) => {}
                Err(e) => {
                    if self.config.ignore_errors {
                        // 忽略错误模式：静默跳过错误，不输出任何信息
                        // 与原生 sysctl -e 行为一致
                    } else {
                        // 严格模式：输出错误但继续处理后续参数
                        // 与原生 sysctl 行为一致
                        eprintln!("{}", self.formatter.format_error(&e));

                        // OperationNotPermitted 错误不影响退出码（退出码为 0）
                        // 与原生 sysctl 行为一致
                        if !matches!(e, SysctlError::OperationNotPermitted { .. }) {
                            has_error = true;
                            if first_error.is_none() {
                                first_error = Some(e);
                            }
                        }
                    }
                }
            }
        }

        // 如果有错误且不是忽略错误模式，返回第一个错误（保持其退出码）
        // 但使用空 key/message 避免重复输出错误消息
        if has_error {
            if let Some(err) = first_error {
                match err {
                    SysctlError::Parse { .. } => Err(SysctlError::Parse {
                        message: String::new(),
                    }),
                    _ => Err(SysctlError::NotFound { key: String::new() }),
                }
            } else {
                Err(SysctlError::NotFound { key: String::new() })
            }
        } else {
            Ok(())
        }
    }

    /// 设置参数值（从字符串解析）
    ///
    /// 执行 `sysctl -w <key>=<value>` 操作，设置指定参数的值。
    #[allow(dead_code)]
    fn set_variables(&self, assignments: &[String]) -> Result<()> {
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;

        for assignment in assignments {
            // 解析 "parameter=value" 格式
            let (key, value) = match self.parse_assignment(assignment) {
                Some((k, v)) => (k, v),
                None => {
                    if !self.config.ignore_errors {
                        eprintln!(
                            "{}",
                            self.formatter.format_error(&SysctlError::Parse {
                                message: format!("invalid assignment: {}", assignment),
                            })
                        );
                        has_error = true;
                        if first_error.is_none() {
                            first_error = Some(SysctlError::Parse {
                                message: format!("invalid assignment: {}", assignment),
                            });
                        }
                    }
                    continue;
                }
            };

            // 执行写入操作
            match self.set_variable(key, value) {
                Ok(()) => {}
                Err(e) => {
                    if self.config.ignore_errors {
                        // 忽略错误模式：静默跳过错误，不输出任何信息
                        // 与原生 sysctl -e 行为一致
                    } else {
                        // 严格模式：输出错误但继续处理后续参数
                        // 与原生 sysctl 行为一致
                        eprintln!("{}", self.formatter.format_error(&e));

                        // OperationNotPermitted 错误不影响退出码（退出码为 0）
                        // 与原生 sysctl 行为一致
                        if !matches!(e, SysctlError::OperationNotPermitted { .. }) {
                            has_error = true;
                            if first_error.is_none() {
                                first_error = Some(e);
                            }
                        }
                    }
                }
            }
        }

        // 如果有错误且不是忽略错误模式，返回第一个错误（保持其退出码）
        // 但使用空 key/message 避免重复输出错误消息
        if has_error {
            if let Some(err) = first_error {
                match err {
                    SysctlError::Parse { .. } => Err(SysctlError::Parse {
                        message: String::new(),
                    }),
                    _ => Err(SysctlError::NotFound { key: String::new() }),
                }
            } else {
                Err(SysctlError::NotFound { key: String::new() })
            }
        } else {
            Ok(())
        }
    }

    /// 设置单个参数
    ///
    /// 根据配置的 dry_run 和 quiet 选项执行写入操作。
    fn set_variable(&self, key: &str, value: &str) -> Result<()> {
        self.set_variable_internal(key, value, false)
    }

    /// 设置单个参数（内部实现）
    ///
    /// 根据配置的 dry_run 和 quiet 选项执行写入操作。
    ///
    /// # 参数
    ///
    /// * `key` - 参数名
    /// * `value` - 参数值
    /// * `from_config_file` - 是否来自配置文件
    fn set_variable_internal(&self, key: &str, value: &str, from_config_file: bool) -> Result<()> {
        // 检查是否包含通配符
        if key.contains('*') {
            // 通配符参数：需要特殊处理
            return self.set_variable_wildcard(key, value);
        }

        // 如果值为空且来自配置文件，表示这是一个读取操作，不需要输出
        // 与原生 sysctl 行为一致：配置文件中没有值的行不会输出
        // 这在 dry_run 和非 dry_run 模式下都适用
        if value.is_empty() && from_config_file {
            return Ok(());
        }

        if self.config.dry_run {
            // 试运行模式：检查参数是否可写但不实际写入
            let param = self.collector.check_param_writable(key)?;
            // 在 dry_run 模式下，总是输出将要设置的值（忽略 quiet 选项）
            // 这与原生 sysctl 行为一致：dry_run 是预览模式，用户需要看到将要设置的值
            let param_with_value = param.with_value(value);
            self.output_param(&param_with_value)?;
        } else {
            // 实际写入
            self.collector.write_param(key, value)?;
            if !self.config.quiet {
                // 回显设置的参数
                let param = SysctlParam::from_name(key).with_value(value);
                self.output_param(&param)?;
            }
        }

        Ok(())
    }

    /// 设置通配符参数
    ///
    /// 处理包含通配符的参数设置。
    /// 与原生 sysctl 行为一致：展开通配符并输出所有匹配的参数（除了 all 和 default）。
    fn set_variable_wildcard(&self, pattern: &str, value: &str) -> Result<()> {
        // 展开通配符获取所有匹配的参数
        let matches = self.collector.expand_wildcard(pattern)?;

        if matches.is_empty() {
            return Err(SysctlError::NotFound {
                key: pattern.to_string(),
            });
        }

        // 写入所有匹配的参数
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;

        for param_name in &matches {
            if self.config.dry_run {
                // 试运行模式：检查参数是否可写但不实际写入
                match self.collector.check_param_writable(param_name) {
                    Ok(_) => {
                        // 只输出非 all 和 default 的接口
                        // 与原生 sysctl 行为一致
                        if !param_name.contains(".all.") && !param_name.contains(".default.") {
                            let param = SysctlParam::from_name(param_name).with_value(value);
                            if let Err(e) = self.output_param(&param) {
                                has_error = true;
                                if first_error.is_none() {
                                    first_error = Some(e);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        has_error = true;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            } else {
                // 实际写入
                match self.collector.write_param(param_name, value) {
                    Ok(()) => {
                        if !self.config.quiet {
                            // 只输出非 all 和 default 的接口
                            if !param_name.contains(".all.") && !param_name.contains(".default.") {
                                let param = SysctlParam::from_name(param_name).with_value(value);
                                if let Err(e) = self.output_param(&param) {
                                    has_error = true;
                                    if first_error.is_none() {
                                        first_error = Some(e);
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        has_error = true;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            }
        }

        if has_error {
            if let Some(err) = first_error {
                return Err(err);
            }
        }

        Ok(())
    }

    /// 从多个配置文件加载参数
    ///
    /// 执行 `sysctl -p [file1] -p [file2] ...` 操作，依次从多个配置文件加载参数设置。
    fn load_files(&self, files: &[String]) -> Result<()> {
        // 如果没有指定文件，使用默认配置文件
        if files.is_empty() {
            return self.load_file("/etc/sysctl.conf");
        }

        // 依次加载每个文件
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;

        for file in files {
            match self.load_file(file) {
                Ok(()) => {}
                Err(e) => {
                    // 记录错误但继续处理后续文件
                    has_error = true;
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                }
            }
        }

        // 如果有错误，返回第一个错误
        if has_error {
            if let Some(err) = first_error {
                Err(err)
            } else {
                Err(SysctlError::NotFound { key: String::new() })
            }
        } else {
            Ok(())
        }
    }

    /// 从配置文件加载参数
    ///
    /// 执行 `sysctl -p [file]` 操作，从配置文件加载参数设置。
    fn load_file(&self, file: &str) -> Result<()> {
        // 使用提供的文件路径
        let path_obj = Path::new(file);

        // 加载配置文件
        let params = self.collector.load_file(path_obj)?;

        // 处理每个参数设置
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;
        for (name, value) in params {
            // 检查参数名是否以 - 开头（表示忽略错误）
            let (key, ignore_error) = if let Some(stripped) = name.strip_prefix('-') {
                (stripped, true)
            } else {
                (name.as_str(), false)
            };

            // 执行写入操作
            match self.set_variable_internal(key, &value, true) {
                Ok(()) => {}
                Err(e) => {
                    if ignore_error || self.config.ignore_errors {
                        // 忽略错误模式：静默跳过错误，不输出任何信息
                        // 与原生 sysctl -e 行为一致
                    } else {
                        // 严格模式：输出错误但继续处理其他参数
                        eprintln!("{}", self.formatter.format_error(&e));
                        has_error = true;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            }
        }

        // 如果有错误且不是忽略错误模式，返回第一个错误（保持其退出码）
        // 但使用空 key/message 避免重复输出错误消息
        if has_error {
            if let Some(err) = first_error {
                match err {
                    SysctlError::Parse { .. } => Err(SysctlError::Parse {
                        message: String::new(),
                    }),
                    _ => Err(SysctlError::NotFound { key: String::new() }),
                }
            } else {
                Err(SysctlError::NotFound { key: String::new() })
            }
        } else {
            Ok(())
        }
    }

    /// 从系统目录加载配置
    ///
    /// 执行 `sysctl --system` 操作，从系统配置目录加载所有配置文件。
    fn load_system(&self) -> Result<()> {
        // 加载系统配置
        let (files, params) = self.collector.load_system()?;

        // 输出加载的文件列表
        for file in &files {
            println!("* Applying {} ...", file.display());
        }

        // 处理每个参数设置
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;
        for (name, value) in params {
            // 检查参数名是否以 - 开头（表示忽略错误）
            let (key, ignore_error) = if let Some(stripped) = name.strip_prefix('-') {
                (stripped, true)
            } else {
                (name.as_str(), false)
            };

            // 执行写入操作
            match self.set_variable_internal(key, &value, true) {
                Ok(()) => {}
                Err(e) => {
                    if ignore_error || self.config.ignore_errors {
                        // 忽略错误模式：静默跳过错误，不输出任何信息
                        // 与原生 sysctl -e 行为一致
                    } else {
                        // 输出错误但继续处理其他参数
                        eprintln!("{}", self.formatter.format_error(&e));
                        has_error = true;
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            }
        }

        // 如果有错误且不是忽略错误模式，返回第一个错误（保持其退出码）
        // 但使用空 key/message 避免重复输出错误消息
        if has_error {
            if let Some(err) = first_error {
                match err {
                    SysctlError::Parse { .. } => Err(SysctlError::Parse {
                        message: String::new(),
                    }),
                    _ => Err(SysctlError::NotFound { key: String::new() }),
                }
            } else {
                Err(SysctlError::NotFound { key: String::new() })
            }
        } else {
            Ok(())
        }
    }

    /// 解析赋值表达式
    ///
    /// 将 "parameter=value" 格式的字符串解析为参数名和值。
    ///
    /// # 参数
    ///
    /// * `assignment` - 赋值表达式字符串
    ///
    /// # 返回
    ///
    /// 如果解析成功，返回 Some((key, value))；否则返回 None。
    fn parse_assignment<'a>(&self, assignment: &'a str) -> Option<(&'a str, &'a str)> {
        let eq_pos = assignment.find('=')?;
        let key = assignment[..eq_pos].trim();
        let value = assignment[eq_pos + 1..].trim();

        if key.is_empty() {
            None
        } else {
            Some((key, value))
        }
    }

    /// 输出单个参数
    ///
    /// 将参数格式化并输出到 stdout。
    fn output_param(&self, param: &SysctlParam) -> Result<()> {
        let output = self.formatter.format_param(param);
        self.write_output(&output)
    }

    /// 输出多个参数
    ///
    /// 将参数列表格式化并输出到 stdout。
    fn output_params(&self, params: &[SysctlParam]) -> Result<()> {
        if params.is_empty() {
            return Ok(());
        }

        let output = self.formatter.format_params(params);
        // 如果格式化后的输出为空，不输出任何内容（包括换行符）
        if output.is_empty() {
            return Ok(());
        }
        self.write_output(&output)
    }

    /// 写入输出
    ///
    /// 将字符串写入 stdout，根据输出模式决定是否添加换行符。
    fn write_output(&self, output: &str) -> Result<()> {
        let stdout = io::stdout();
        let mut handle = stdout.lock();

        if self.config.output_mode.is_binary() {
            // Binary 模式：不添加换行符
            write!(handle, "{}", output)?;
        } else {
            // 其他模式：添加换行符
            writeln!(handle, "{}", output)?;
        }

        handle.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OutputMode;

    #[test]
    fn test_runner_new() {
        let config = Config::default();
        let runner = Runner::new(config);
        assert_eq!(runner.config.output_mode, OutputMode::Standard);
    }

    #[test]
    fn test_runner_debug() {
        let config = Config::default();
        let runner = Runner::new(config);
        let debug_str = format!("{:?}", runner);
        assert!(debug_str.contains("Runner"));
    }

    #[test]
    fn test_parse_assignment_valid() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("kernel.hostname=myhost");
        assert_eq!(result, Some(("kernel.hostname", "myhost")));
    }

    #[test]
    fn test_parse_assignment_with_spaces() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("kernel.hostname = myhost");
        assert_eq!(result, Some(("kernel.hostname", "myhost")));
    }

    #[test]
    fn test_parse_assignment_empty_value() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("kernel.hostname=");
        assert_eq!(result, Some(("kernel.hostname", "")));
    }

    #[test]
    fn test_parse_assignment_no_equals() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("kernel.hostname");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_assignment_empty_key() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("=value");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_assignment_value_with_equals() {
        let config = Config::default();
        let runner = Runner::new(config);

        let result = runner.parse_assignment("kernel.test=value=with=equals");
        assert_eq!(result, Some(("kernel.test", "value=with=equals")));
    }
}
