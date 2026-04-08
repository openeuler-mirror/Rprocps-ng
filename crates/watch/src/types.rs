//! 核心类型定义
//!
//! 本模块定义了 watch 命令使用的所有核心数据类型，包括：
//! - 配置类型（Config, ColorMode, DiffMode 等）
//! - 运行时类型（CommandOutput, DisplayState 等）
//! - 错误类型（WatchError）

/// 颜色模式
///
/// 控制 ANSI 颜色序列的解释方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// 自动检测终端是否支持颜色
    Auto,
    /// 总是解释颜色序列
    Always,
    /// 从不解释颜色序列
    Never,
}

/// 差异高亮模式
///
/// 控制输出变化的高亮显示方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMode {
    /// 临时高亮：仅在下一次更新前高亮变化
    Temporary,
    /// 永久高亮：持续高亮所有变化，直到输出再次改变
    Permanent,
}

/// 退出条件
///
/// 定义 watch 命令何时应该退出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitCondition {
    /// 用户中断（Ctrl+C）
    UserInterrupt,
    /// 命令返回非零退出码时退出（-e, --errexit）
    OnError,
    /// 输出发生变化时退出（-g, --chgexit）
    OnChange,
    /// 输出在指定次数内未发生变化时退出（-q, --equexit）
    /// 参数为连续未变化的次数
    OnNoChange(usize),
}

/// watch 命令的配置
///
/// 包含所有命令行选项和运行时配置。
#[derive(Debug, Clone)]
pub struct Config {
    /// 要执行的命令及其参数
    pub command: Vec<String>,

    /// 执行间隔（秒），默认为 2.0
    /// 对应 -n, --interval 选项
    pub interval: f64,

    /// 是否使用精确间隔模式
    /// 对应 -p, --precise 选项
    pub precise: bool,

    /// 是否显示标题栏
    /// 对应 -t, --no-title 选项（取反）
    pub show_title: bool,

    /// 是否启用自动换行
    /// 对应 -w, --no-wrap 选项（取反）
    pub wrap: bool,

    /// 是否使用 exec 直接执行命令（不通过 shell）
    /// 对应 -x, --exec 选项
    pub use_exec: bool,

    /// 颜色模式
    /// 对应 -c, --color 和 -C, --no-color 选项
    pub color_mode: ColorMode,

    /// 差异高亮模式（None 表示不启用差异检测）
    /// 对应 -d, --differences 选项
    pub diff_mode: Option<DiffMode>,

    /// 退出条件
    /// 对应 -e, --errexit, -g, --chgexit, -q, --equexit 选项
    pub exit_condition: ExitCondition,

    /// 命令返回非零退出码时是否发出蜂鸣声
    /// 对应 -b, --beep 选项
    pub beep_on_error: bool,

    /// 终端大小改变时是否重新运行命令
    /// 对应 -r, --no-rerun 选项（取反）
    pub rerun_on_resize: bool,
}

impl Config {
    /// 创建一个新的配置实例，使用默认值
    ///
    /// # 默认值
    /// - `command`: 空向量（需要后续设置）
    /// - `interval`: 2.0 秒
    /// - `precise`: false（简单间隔模式）
    /// - `show_title`: true（显示标题栏）
    /// - `wrap`: true（启用自动换行）
    /// - `use_exec`: false（通过 shell 执行）
    /// - `color_mode`: ColorMode::Auto（自动检测）
    /// - `diff_mode`: None（不启用差异检测）
    /// - `exit_condition`: ExitCondition::UserInterrupt（仅用户中断时退出）
    /// - `beep_on_error`: false（不发出蜂鸣声）
    /// - `rerun_on_resize`: true（终端大小改变时重新运行）
    pub fn new() -> Self {
        Self::default()
    }

    /// 验证配置的有效性
    ///
    /// # 验证规则
    /// - `interval` 必须大于 0
    /// - `command` 不能为空
    /// - 如果 `exit_condition` 是 `OnNoChange(n)`，则 n 必须大于 0
    ///
    /// # 返回值
    /// - `Ok(())` - 配置有效
    /// - `Err(String)` - 配置无效，返回错误消息
    ///
    /// # 示例
    /// ```
    /// # use watch::types::Config;
    /// let mut config = Config::new();
    /// config.command = vec!["echo".to_string(), "hello".to_string()];
    /// assert!(config.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        // 验证 interval > 0
        if self.interval <= 0.0 {
            return Err(format!(
                "Interval must be greater than 0, got {}. Use a positive number (e.g., 1.0, 2.5)",
                self.interval
            ));
        }

        // 验证 interval 不是 NaN
        if self.interval.is_nan() {
            return Err(
                "Interval cannot be NaN (Not a Number). Please provide a valid number.".to_string(),
            );
        }

        // 验证 interval 不是无穷大
        if self.interval.is_infinite() {
            return Err("Interval cannot be infinite. Please provide a finite number.".to_string());
        }

        // 验证 command 不为空
        if self.command.is_empty() {
            return Err(
                "Command cannot be empty. Please specify a command to execute.".to_string(),
            );
        }

        // 验证 command 名称不为空
        if !self.command.is_empty() && self.command[0].is_empty() {
            return Err(
                "Command name cannot be empty. The first argument must be a valid command."
                    .to_string(),
            );
        }

        // 验证 OnNoChange 参数 > 0
        if let ExitCondition::OnNoChange(cycles) = self.exit_condition {
            if cycles == 0 {
                return Err("Equexit cycles must be greater than 0. Specify how many consecutive unchanged outputs should trigger exit.".to_string());
            }
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            command: Vec::new(),
            interval: 2.0,
            precise: false,
            show_title: true,
            wrap: true,
            use_exec: false,
            color_mode: ColorMode::Auto,
            diff_mode: None,
            exit_condition: ExitCondition::UserInterrupt,
            beep_on_error: false,
            rerun_on_resize: true,
        }
    }
}

/// 命令执行的输出结果
///
/// 包含命令执行后的所有输出信息和元数据。
#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// 标准输出内容
    pub stdout: String,

    /// 标准错误输出内容
    pub stderr: String,

    /// 命令的退出码
    pub exit_code: i32,

    /// 命令执行完成的时间戳
    pub timestamp: std::time::Instant,
}

/// 显示状态
///
/// 管理当前和历史输出，以及检测到的变化。
#[derive(Debug)]
pub struct DisplayState {
    /// 当前输出内容
    pub current_output: String,

    /// 上一次的输出内容（用于差异检测）
    pub previous_output: Option<String>,

    /// 检测到的变化列表
    pub changes: Vec<Change>,

    /// 终端大小（宽度，高度）
    pub terminal_size: (u16, u16),

    /// 命令执行次数
    pub run_count: usize,
}

/// 输出变化
///
/// 表示输出中的一个变化位置和类型。
#[derive(Debug, Clone)]
pub struct Change {
    /// 变化所在的行号（从 0 开始）
    pub line: usize,

    /// 变化所在的列范围（起始列，结束列）
    pub columns: (usize, usize),

    /// 变化的类型
    pub change_type: ChangeType,
}

/// 变化类型
///
/// 定义输出中可能出现的变化类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeType {
    /// 新增的内容
    Added,
    /// 删除的内容
    Removed,
    /// 修改的内容
    Modified,
}

/// watch 命令的错误类型
///
/// 统一的错误处理机制，涵盖所有可能的错误情况。
#[derive(Debug)]
pub enum WatchError {
    /// 命令执行错误
    ExecuteError(&'static str, Option<std::io::Error>),

    /// 显示相关错误
    DisplayError(&'static str),

    /// 终端操作错误
    TerminalError(&'static str, Option<std::io::Error>),

    /// 配置错误
    ConfigError(&'static str),

    /// I/O 错误
    IoError(std::io::Error),
}

impl std::fmt::Display for WatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WatchError::ExecuteError(msg, err) => {
                if let Some(e) = err {
                    write!(f, "Command execution error: {}: {}", msg, e)
                } else {
                    write!(f, "Command execution error: {}", msg)
                }
            }
            WatchError::DisplayError(msg) => write!(f, "Display error: {}", msg),
            WatchError::TerminalError(msg, err) => {
                if let Some(e) = err {
                    write!(f, "Terminal error: {}: {}", msg, e)
                } else {
                    write!(f, "Terminal error: {}", msg)
                }
            }
            WatchError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            WatchError::IoError(err) => write!(f, "I/O error: {}", err),
        }
    }
}

impl std::error::Error for WatchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WatchError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for WatchError {
    fn from(err: std::io::Error) -> Self {
        WatchError::IoError(err)
    }
}

impl std::fmt::Display for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Watch Configuration:")?;
        writeln!(f, "  Command: {}", self.command.join(" "))?;
        writeln!(f, "  Interval: {:.1}s", self.interval)?;
        writeln!(f, "  Precise: {}", self.precise)?;
        writeln!(f, "  Show Title: {}", self.show_title)?;
        writeln!(f, "  Wrap: {}", self.wrap)?;
        writeln!(f, "  Use Exec: {}", self.use_exec)?;
        writeln!(f, "  Color Mode: {:?}", self.color_mode)?;
        writeln!(f, "  Diff Mode: {:?}", self.diff_mode)?;
        writeln!(f, "  Exit Condition: {:?}", self.exit_condition)?;
        writeln!(f, "  Beep on Error: {}", self.beep_on_error)?;
        write!(f, "  Rerun on Resize: {}", self.rerun_on_resize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    // ColorMode 测试
    #[test]
    fn test_color_mode_equality() {
        assert_eq!(ColorMode::Auto, ColorMode::Auto);
        assert_eq!(ColorMode::Always, ColorMode::Always);
        assert_eq!(ColorMode::Never, ColorMode::Never);
        assert_ne!(ColorMode::Auto, ColorMode::Always);
    }

    #[test]
    fn test_color_mode_copy() {
        let mode = ColorMode::Auto;
        let mode2 = mode;
        assert_eq!(mode, mode2);
    }

    // DiffMode 测试
    #[test]
    fn test_diff_mode_equality() {
        assert_eq!(DiffMode::Temporary, DiffMode::Temporary);
        assert_eq!(DiffMode::Permanent, DiffMode::Permanent);
        assert_ne!(DiffMode::Temporary, DiffMode::Permanent);
    }

    // ExitCondition 测试
    #[test]
    fn test_exit_condition_equality() {
        assert_eq!(ExitCondition::UserInterrupt, ExitCondition::UserInterrupt);
        assert_eq!(ExitCondition::OnError, ExitCondition::OnError);
        assert_eq!(ExitCondition::OnChange, ExitCondition::OnChange);
        assert_eq!(ExitCondition::OnNoChange(5), ExitCondition::OnNoChange(5));
        assert_ne!(ExitCondition::OnNoChange(5), ExitCondition::OnNoChange(10));
    }

    #[test]
    fn test_exit_condition_clone() {
        let cond = ExitCondition::OnNoChange(5);
        let cond2 = cond.clone();
        assert_eq!(cond, cond2);
    }

    // Config 测试
    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.interval, 2.0);
        assert!(!config.precise);
        assert!(config.show_title);
        assert!(config.wrap);
        assert!(!config.use_exec);
        assert_eq!(config.color_mode, ColorMode::Auto);
        assert_eq!(config.diff_mode, None);
        assert_eq!(config.exit_condition, ExitCondition::UserInterrupt);
        assert!(!config.beep_on_error);
        assert!(config.rerun_on_resize);
        assert!(config.command.is_empty());
    }

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert_eq!(config.interval, 2.0);
    }

    #[test]
    fn test_config_validate_valid() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "hello".to_string()];
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validate_invalid_interval_zero() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = 0.0;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_lowercase().contains("interval"));
    }

    #[test]
    fn test_config_validate_invalid_interval_negative() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = -1.0;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_lowercase().contains("interval"));
    }

    #[test]
    fn test_config_validate_invalid_interval_nan() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = f64::NAN;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("NaN"));
    }

    #[test]
    fn test_config_validate_invalid_interval_infinite() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = f64::INFINITY;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("infinite"));
    }

    #[test]
    fn test_config_validate_empty_command() {
        let config = Config::new();
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("command"));
    }

    #[test]
    fn test_config_validate_empty_command_name() {
        let mut config = Config::new();
        config.command = vec!["".to_string()];
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("name cannot be empty"));
    }

    #[test]
    fn test_config_validate_on_no_change_zero() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(0);
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cycles"));
    }

    #[test]
    fn test_config_validate_on_no_change_valid() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(5);
        assert!(config.validate().is_ok());
    }

    // CommandOutput 测试
    #[test]
    fn test_command_output_clone() {
        let output = CommandOutput {
            stdout: "hello".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };
        let output2 = output.clone();
        assert_eq!(output.stdout, output2.stdout);
        assert_eq!(output.stderr, output2.stderr);
        assert_eq!(output.exit_code, output2.exit_code);
    }

    // ChangeType 测试
    #[test]
    fn test_change_type_equality() {
        assert_eq!(ChangeType::Added, ChangeType::Added);
        assert_eq!(ChangeType::Removed, ChangeType::Removed);
        assert_eq!(ChangeType::Modified, ChangeType::Modified);
        assert_ne!(ChangeType::Added, ChangeType::Removed);
    }

    #[test]
    fn test_change_type_copy() {
        let ct = ChangeType::Modified;
        let ct2 = ct;
        assert_eq!(ct, ct2);
    }

    // Change 测试
    #[test]
    fn test_change_clone() {
        let change = Change {
            line: 5,
            columns: (10, 20),
            change_type: ChangeType::Modified,
        };
        let change2 = change.clone();
        assert_eq!(change.line, change2.line);
        assert_eq!(change.columns, change2.columns);
        assert_eq!(change.change_type, change2.change_type);
    }

    // WatchError 测试
    #[test]
    fn test_watch_error_display() {
        let err = WatchError::ExecuteError("test error", None);
        let display = format!("{}", err);
        assert!(display.contains("Command execution error"));
        assert!(display.contains("test error"));
    }

    #[test]
    fn test_watch_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let watch_err: WatchError = io_err.into();
        match watch_err {
            WatchError::IoError(_) => (),
            _ => panic!("Expected IoError variant"),
        }
    }

    #[test]
    fn test_watch_error_source() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let watch_err = WatchError::IoError(io_err);
        assert!(watch_err.source().is_some());

        let config_err = WatchError::ConfigError("test");
        assert!(config_err.source().is_none());
    }

    // Config Display 测试
    #[test]
    fn test_config_display() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "hello".to_string()];
        config.interval = 1.5;

        let display = format!("{}", config);
        assert!(display.contains("Watch Configuration:"));
        assert!(display.contains("Command: echo hello"));
        assert!(display.contains("Interval: 1.5s"));
        assert!(display.contains("Precise: false"));
        assert!(display.contains("Show Title: true"));
    }

    #[test]
    fn test_config_display_with_options() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.precise = true;
        config.show_title = false;
        config.color_mode = ColorMode::Always;
        config.diff_mode = Some(DiffMode::Permanent);
        config.exit_condition = ExitCondition::OnError;

        let display = format!("{}", config);
        assert!(display.contains("Precise: true"));
        assert!(display.contains("Show Title: false"));
        assert!(display.contains("Color Mode: Always"));
        assert!(display.contains("Diff Mode: Some(Permanent)"));
        assert!(display.contains("Exit Condition: OnError"));
    }

    #[test]
    fn test_config_display_multiline() {
        let mut config = Config::new();
        config.command = vec!["ls".to_string(), "-la".to_string()];

        let display = format!("{}", config);
        let lines: Vec<&str> = display.lines().collect();

        // 验证有多行输出
        assert!(lines.len() >= 10);
        // 验证第一行是标题
        assert_eq!(lines[0], "Watch Configuration:");
        // 验证每个配置项都有缩进
        for line in &lines[1..] {
            assert!(line.starts_with("  "));
        }
    }
}
