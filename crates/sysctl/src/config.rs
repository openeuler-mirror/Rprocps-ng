//! 配置管理模块
//!
//! 本模块负责管理 sysctl 命令的运行时配置，包括操作类型、输出模式和各种选项。

use crate::error::{Result, SysctlError};
use crate::types::{Operation, OutputMode};

/// 运行时配置
///
/// 包含 sysctl 命令执行所需的所有配置信息。
#[derive(Debug, Clone)]
pub struct Config {
    /// 操作类型
    pub operation: Operation,

    /// 输出模式
    pub output_mode: OutputMode,

    /// 是否忽略错误
    pub ignore_errors: bool,

    /// 是否安静模式（不回显）
    pub quiet: bool,

    /// 是否试运行
    pub dry_run: bool,

    /// 是否包含废弃的参数
    pub include_deprecated: bool,

    /// 正则表达式模式（用于过滤输出）
    /// 当使用 -r 选项时，只输出匹配该模式的参数
    /// 如果有多个 -r 选项，只使用最后一个
    pub pattern: Option<String>,
}

impl Config {
    /// 创建新的配置实例
    ///
    /// # 参数
    ///
    /// * `operation` - 操作类型
    /// * `output_mode` - 输出模式
    /// * `ignore_errors` - 是否忽略错误
    /// * `quiet` - 是否安静模式
    /// * `dry_run` - 是否试运行
    /// * `include_deprecated` - 是否包含废弃的参数
    ///
    /// # 返回值
    ///
    /// 返回新的 `Config` 实例
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::config::Config;
    /// use sysctl::types::{Operation, OutputMode};
    ///
    /// let config = Config::new(
    ///     Operation::DisplayAll,
    ///     OutputMode::Standard,
    ///     false,
    ///     false,
    ///     false,
    ///     false,
    /// );
    /// ```
    pub fn new(
        operation: Operation,
        output_mode: OutputMode,
        ignore_errors: bool,
        quiet: bool,
        dry_run: bool,
        include_deprecated: bool,
    ) -> Self {
        Self {
            operation,
            output_mode,
            ignore_errors,
            quiet,
            dry_run,
            include_deprecated,
            pattern: None,
        }
    }

    /// 从 CLI 参数构建配置
    ///
    /// 根据命令行参数确定操作类型、输出模式和其他选项。
    ///
    /// # 参数
    ///
    /// * `cli` - CLI 参数结构
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(Config)`，失败返回 `Err(SysctlError)`
    ///
    /// # 错误
    ///
    /// - 当输出模式选项冲突时（如同时使用 -n 和 -N）
    /// - 当操作类型无法确定时
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::cli::Cli;
    /// use sysctl::config::Config;
    ///
    /// let cli = Cli::parse_args();
    /// let config = Config::from_cli(&cli).expect("Failed to build config");
    /// ```
    pub fn from_cli(cli: &crate::cli::Cli) -> Result<Self> {
        // 检查 -N 和 -q 不能共存
        if cli.names && cli.quiet {
            return Err(SysctlError::Parse {
                message: "options -N and -q cannot coexist".to_string(),
            });
        }

        // 确定输出模式
        let output_mode = Self::determine_output_mode(cli)?;

        // 确定操作类型
        let operation = Self::determine_operation(cli)?;

        // 获取 pattern（如果有多个，只使用最后一个）
        let pattern = cli.pattern.last().cloned();

        // 构建配置
        Ok(Self {
            operation,
            output_mode,
            ignore_errors: cli.ignore,
            quiet: cli.quiet,
            dry_run: cli.dry_run,
            include_deprecated: cli.deprecated,
            pattern,
        })
    }

    /// 确定操作类型
    ///
    /// 根据 CLI 参数确定要执行的操作类型。
    /// 处理操作之间的优先级和冲突。
    ///
    /// 优先级顺序：
    /// 1. --system（从系统目录加载）
    /// 2. -p/--load（从文件加载）
    /// 3. -a/-A/-X（显示所有参数）
    /// 4. 写入操作（参数包含 = 或使用 -w）
    /// 5. 读取操作（指定参数名）
    /// 6. 默认显示所有参数
    ///
    /// # 参数
    ///
    /// * `cli` - CLI 参数结构
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(Operation)`，失败返回 `Err(SysctlError)`
    ///
    /// # 错误
    ///
    /// - 当写入操作没有指定参数时
    /// - 当参数格式不正确时
    fn determine_operation(cli: &crate::cli::Cli) -> Result<Operation> {
        // 优先级 1: --system
        if cli.is_load_system() {
            return Ok(Operation::LoadSystem);
        }

        // 优先级 2: -p/--load
        if cli.is_load_file() {
            let paths = cli.get_load_file_paths();
            return Ok(Operation::LoadFile(paths));
        }

        // 优先级 3: -a/-A/-X（显示所有参数）
        if cli.is_display_all() {
            return Ok(Operation::DisplayAll);
        }

        // 优先级 4: 写入操作
        if cli.is_write_operation() {
            let write_params = cli.parse_write_params().map_err(|errors| {
                // 输出所有错误消息
                for error in errors {
                    eprintln!("sysctl: {}", error);
                }
                // 返回一个空消息的 Parse 错误，表示错误已经输出过了
                SysctlError::Parse {
                    message: String::new(),
                }
            })?;

            if write_params.is_empty() {
                return Err(SysctlError::Parse {
                    message: "no variables specified".to_string(),
                });
            }

            return Ok(Operation::Write(write_params));
        }

        // 优先级 5: 读取操作或 -r 选项
        // 注意：当使用 -r 选项时，额外的参数会被过滤（与原生 sysctl 行为一致）
        // 例如：
        // - sysctl -r "kernel.*" vm.swappiness → 不输出任何内容（vm.swappiness 不匹配 kernel.*）
        // - sysctl -r "^kernel\\.os" kernel.ostype → 输出 kernel.ostype（匹配模式）
        let read_params = cli.get_read_params();

        // 如果使用了 -r 选项
        if !cli.pattern.is_empty() {
            // 如果同时有具体参数，只读取匹配模式的参数
            // 这与原生 sysctl 行为一致
            if !read_params.is_empty() {
                // 获取最后一个 pattern（如果有多个 -r 选项）
                let pattern_str = cli.pattern.last().unwrap();

                // 编译正则表达式
                let regex = match regex::Regex::new(pattern_str) {
                    Ok(r) => r,
                    Err(_) => {
                        return Err(SysctlError::Parse {
                            message: format!("invalid regex pattern: {}", pattern_str),
                        });
                    }
                };

                // 过滤出匹配模式的参数
                let filtered_params: Vec<String> = read_params
                    .into_iter()
                    .filter(|param| regex.is_match(param))
                    .collect();

                // 返回过滤后的参数列表（可能为空）
                return Ok(Operation::Read(filtered_params));
            }
            // 如果只有 -r 选项没有其他参数，报错
            return Err(SysctlError::Parse {
                message: "no variables specified".to_string(),
            });
        }

        // 如果有具体参数且没有 -r 选项，执行读取操作
        if !read_params.is_empty() {
            return Ok(Operation::Read(read_params));
        }

        // 默认: 没有指定任何变量，报错
        // 与原生 sysctl 行为一致
        Err(SysctlError::Parse {
            message: "no variables specified".to_string(),
        })
    }

    /// 确定输出模式
    ///
    /// 根据 CLI 参数确定输出格式。
    /// 检测并处理冲突的输出选项（-N 和 -n 互斥）。
    ///
    /// # 参数
    ///
    /// * `cli` - CLI 参数结构
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(OutputMode)`，失败返回 `Err(SysctlError)`
    ///
    /// # 错误
    ///
    /// - 当同时使用 -N 和 -n 选项时（由 clap 的 ArgGroup 处理）
    ///
    /// # 输出模式优先级
    ///
    /// - `-N/--names`: 仅显示参数名，优先级最高
    /// - `-b/--binary`: 二进制模式（无换行符），优先级次之
    /// - `-n/--values`: 仅显示参数值
    /// - 默认: 标准模式（name = value）
    ///
    /// 注意：
    /// - 当同时使用 -N 和其他选项时，-N 优先（与原生 sysctl 行为一致）
    /// - 当同时使用 -b 和 -n 时，-b 优先（与原生 sysctl 行为一致）
    fn determine_output_mode(cli: &crate::cli::Cli) -> Result<OutputMode> {
        // -N 选项优先级最高，即使同时使用 -b 或 -n 也使用 NamesOnly 模式
        // 这与原生 sysctl 行为一致
        if cli.names {
            Ok(OutputMode::NamesOnly)
        } else if cli.binary {
            // -b 选项优先级次之，当同时使用 -b 和 -n 时使用 Binary 模式
            Ok(OutputMode::Binary)
        } else if cli.values {
            Ok(OutputMode::ValuesOnly)
        } else {
            Ok(OutputMode::Standard)
        }
    }

    /// 检查是否为显示所有参数操作
    pub fn is_display_all(&self) -> bool {
        self.operation.is_display_all()
    }

    /// 检查是否为读取操作
    pub fn is_read(&self) -> bool {
        self.operation.is_read()
    }

    /// 检查是否为写入操作
    pub fn is_write(&self) -> bool {
        self.operation.is_write()
    }

    /// 检查是否为加载文件操作
    pub fn is_load_file(&self) -> bool {
        self.operation.is_load_file()
    }

    /// 检查是否为加载系统配置操作
    pub fn is_load_system(&self) -> bool {
        self.operation.is_load_system()
    }

    /// 检查是否为标准输出模式
    pub fn is_standard_output(&self) -> bool {
        self.output_mode.is_standard()
    }

    /// 检查是否为仅名称输出模式
    pub fn is_names_only(&self) -> bool {
        self.output_mode.is_names_only()
    }

    /// 检查是否为仅值输出模式
    pub fn is_values_only(&self) -> bool {
        self.output_mode.is_values_only()
    }

    /// 检查是否为二进制输出模式
    pub fn is_binary(&self) -> bool {
        self.output_mode.is_binary()
    }

    /// 设置操作类型（builder 模式）
    pub fn with_operation(mut self, operation: Operation) -> Self {
        self.operation = operation;
        self
    }

    /// 设置输出模式（builder 模式）
    pub fn with_output_mode(mut self, output_mode: OutputMode) -> Self {
        self.output_mode = output_mode;
        self
    }

    /// 设置是否忽略错误（builder 模式）
    pub fn with_ignore_errors(mut self, ignore_errors: bool) -> Self {
        self.ignore_errors = ignore_errors;
        self
    }

    /// 设置是否安静模式（builder 模式）
    pub fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// 设置是否试运行（builder 模式）
    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// 设置是否包含废弃的参数（builder 模式）
    pub fn with_include_deprecated(mut self, include_deprecated: bool) -> Self {
        self.include_deprecated = include_deprecated;
        self
    }
}

impl Default for Config {
    /// 创建默认配置
    ///
    /// 默认配置：
    /// - 操作类型：DisplayAll
    /// - 输出模式：Standard
    /// - 忽略错误：false
    /// - 安静模式：false
    /// - 试运行：false
    /// - 包含废弃参数：false
    /// - 模式：None
    fn default() -> Self {
        Self {
            operation: Operation::DisplayAll,
            output_mode: OutputMode::Standard,
            ignore_errors: false,
            quiet: false,
            dry_run: false,
            include_deprecated: false,
            pattern: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;

    // ==================== Config::new 测试 ====================

    #[test]
    fn test_config_new() {
        let config = Config::new(
            Operation::DisplayAll,
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(config.is_display_all());
        assert!(config.is_standard_output());
        assert!(!config.ignore_errors);
        assert!(!config.quiet);
        assert!(!config.dry_run);
        assert!(!config.include_deprecated);
    }

    #[test]
    fn test_config_new_with_options() {
        let config = Config::new(
            Operation::DisplayAll,
            OutputMode::ValuesOnly,
            true,
            true,
            true,
            true,
        );

        assert!(config.is_display_all());
        assert!(config.is_values_only());
        assert!(config.ignore_errors);
        assert!(config.quiet);
        assert!(config.dry_run);
        assert!(config.include_deprecated);
    }

    // ==================== Config::from_cli 测试 ====================

    #[test]
    fn test_from_cli_default() {
        // 当没有任何参数时，应该报错 "no variables specified"
        // 与原生 sysctl 行为一致
        let cli = Cli::try_parse_from_args(["sysctl"]).unwrap();
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(matches!(e, SysctlError::Parse { .. }));
        }
    }

    #[test]
    fn test_from_cli_display_all() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_display_all());
    }

    #[test]
    fn test_from_cli_display_all_alias_a() {
        let cli = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_display_all());
    }

    #[test]
    fn test_from_cli_display_all_alias_x() {
        let cli = Cli::try_parse_from_args(["sysctl", "-X"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_display_all());
    }

    #[test]
    fn test_from_cli_read_single() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_read());
        match &config.operation {
            Operation::Read(params) => {
                assert_eq!(params, &vec!["kernel.hostname".to_string()]);
            }
            _ => panic!("Expected Read operation"),
        }
    }

    #[test]
    fn test_from_cli_read_multiple() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_read());
        match &config.operation {
            Operation::Read(params) => {
                assert_eq!(
                    params,
                    &vec!["kernel.hostname".to_string(), "kernel.ostype".to_string()]
                );
            }
            _ => panic!("Expected Read operation"),
        }
    }

    #[test]
    fn test_from_cli_write_with_flag() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_write());
        match &config.operation {
            Operation::Write(params) => {
                assert_eq!(
                    params,
                    &vec![("kernel.hostname".to_string(), "myhost".to_string())]
                );
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_from_cli_write_without_flag() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname=myhost"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_write());
        match &config.operation {
            Operation::Write(params) => {
                assert_eq!(
                    params,
                    &vec![("kernel.hostname".to_string(), "myhost".to_string())]
                );
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_from_cli_write_multiple() {
        let cli = Cli::try_parse_from_args([
            "sysctl",
            "-w",
            "kernel.hostname=myhost",
            "net.ipv4.ip_forward=1",
        ])
        .unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_write());
        match &config.operation {
            Operation::Write(params) => {
                assert_eq!(params.len(), 2);
                assert_eq!(
                    params[0],
                    ("kernel.hostname".to_string(), "myhost".to_string())
                );
                assert_eq!(
                    params[1],
                    ("net.ipv4.ip_forward".to_string(), "1".to_string())
                );
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_from_cli_load_file_default() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_load_file());
        match &config.operation {
            Operation::LoadFile(paths) => {
                assert_eq!(paths, &vec!["/etc/sysctl.conf".to_string()]);
            }
            _ => panic!("Expected LoadFile operation"),
        }
    }

    #[test]
    fn test_from_cli_load_file_custom() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "/custom/sysctl.conf"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_load_file());
        match &config.operation {
            Operation::LoadFile(paths) => {
                assert_eq!(paths, &vec!["/custom/sysctl.conf".to_string()]);
            }
            _ => panic!("Expected LoadFile operation"),
        }
    }

    #[test]
    fn test_from_cli_load_system() {
        let cli = Cli::try_parse_from_args(["sysctl", "--system"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_load_system());
    }

    // ==================== 输出模式测试 ====================

    #[test]
    fn test_from_cli_output_mode_standard() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_standard_output());
        assert_eq!(config.output_mode, OutputMode::Standard);
    }

    #[test]
    fn test_from_cli_output_mode_values() {
        let cli = Cli::try_parse_from_args(["sysctl", "-n", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_values_only());
        assert_eq!(config.output_mode, OutputMode::ValuesOnly);
    }

    #[test]
    fn test_from_cli_output_mode_names() {
        let cli = Cli::try_parse_from_args(["sysctl", "-N", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_names_only());
        assert_eq!(config.output_mode, OutputMode::NamesOnly);
    }

    #[test]
    fn test_from_cli_output_mode_binary() {
        let cli = Cli::try_parse_from_args(["sysctl", "-b", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_binary());
        assert_eq!(config.output_mode, OutputMode::Binary);
    }

    // ==================== 选项测试 ====================

    #[test]
    fn test_from_cli_ignore_errors() {
        let cli = Cli::try_parse_from_args(["sysctl", "-e", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.ignore_errors);
    }

    #[test]
    fn test_from_cli_quiet() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "-q", "-w", "kernel.hostname=myhost"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.quiet);
    }

    #[test]
    fn test_from_cli_dry_run() {
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-w", "kernel.hostname=myhost"])
            .unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.dry_run);
    }

    #[test]
    fn test_from_cli_combined_options() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "-n", "-e"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_display_all());
        assert!(config.is_values_only());
        assert!(config.ignore_errors);
    }

    #[test]
    fn test_from_cli_write_with_quiet_and_dry_run() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "-q", "--dry-run", "-w", "kernel.hostname=myhost"])
                .unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_write());
        assert!(config.quiet);
        assert!(config.dry_run);
    }

    // ==================== 优先级测试 ====================

    #[test]
    fn test_from_cli_priority_system_over_load() {
        let cli = Cli::try_parse_from_args(["sysctl", "--system", "-p"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_load_system());
    }

    #[test]
    fn test_from_cli_priority_load_over_all() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "-a"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_load_file());
    }

    #[test]
    fn test_from_cli_priority_all_over_read() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "kernel.hostname"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.is_display_all());
    }

    #[test]
    fn test_from_cli_priority_write_over_read() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype=Linux"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        // 当参数中包含写入操作时，应该识别为写入操作
        assert!(config.is_write());
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_from_cli_write_missing_value() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname"]).unwrap();
        let result = Config::from_cli(&cli);

        assert!(result.is_err());
        match result {
            Err(SysctlError::Parse { message }) => {
                // 错误消息应该为空，因为已经在 determine_operation 中输出过了
                assert!(message.is_empty());
            }
            _ => panic!("Expected Parse error"),
        }
    }

    #[test]
    fn test_from_cli_names_with_quiet_conflict() {
        // -N 和 -q 不能共存
        let cli = Cli::try_parse_from_args(["sysctl", "-N", "-q", "kernel.hostname"]).unwrap();
        let result = Config::from_cli(&cli);

        assert!(result.is_err());
        match result {
            Err(SysctlError::Parse { message }) => {
                assert_eq!(message, "options -N and -q cannot coexist");
            }
            _ => panic!("Expected Parse error for -N and -q conflict"),
        }
    }

    // ==================== 辅助方法测试 ====================

    #[test]
    fn test_config_is_methods() {
        let config = Config::new(
            Operation::DisplayAll,
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(config.is_display_all());
        assert!(!config.is_read());
        assert!(!config.is_write());
        assert!(!config.is_load_file());
        assert!(!config.is_load_system());
    }

    #[test]
    fn test_config_output_mode_is_methods() {
        let config = Config::new(
            Operation::DisplayAll,
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(config.is_standard_output());
        assert!(!config.is_names_only());
        assert!(!config.is_values_only());
        assert!(!config.is_binary());
    }

    #[test]
    fn test_config_read_operation() {
        let config = Config::new(
            Operation::Read(vec!["kernel.hostname".to_string()]),
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(!config.is_display_all());
        assert!(config.is_read());
        assert!(!config.is_write());
    }

    #[test]
    fn test_config_write_operation() {
        let config = Config::new(
            Operation::Write(vec![("kernel.hostname".to_string(), "myhost".to_string())]),
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(!config.is_display_all());
        assert!(!config.is_read());
        assert!(config.is_write());
    }

    #[test]
    fn test_config_load_file_operation() {
        let config = Config::new(
            Operation::LoadFile(vec!["/etc/sysctl.conf".to_string()]),
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(!config.is_display_all());
        assert!(config.is_load_file());
        assert!(!config.is_load_system());
    }

    #[test]
    fn test_config_load_system_operation() {
        let config = Config::new(
            Operation::LoadSystem,
            OutputMode::Standard,
            false,
            false,
            false,
            false,
        );

        assert!(!config.is_display_all());
        assert!(!config.is_load_file());
        assert!(config.is_load_system());
    }
}
