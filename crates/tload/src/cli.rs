//! 命令行参数解析
//!
//! 本模块负责解析命令行参数并构建配置对象。
//! 支持 tload 命令的所有选项：
//! - 延迟控制（-d, --delay）
//! - 缩放控制（-s, --scale）
//! - TTY 设备（位置参数）
//! - 帮助和版本（-h, --help, -V, --version）

use crate::config::ConfigBuilder;
use crate::types::Config;

/// 打印帮助信息
///
/// 输出 tload 命令的使用说明、选项列表。
/// 格式与 procps-ng tload 命令保持一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" tload [options] [tty]");
    println!();
    println!("Options:");
    println!(" -d, --delay <secs>  update delay in seconds");
    println!(" -s, --scale <num>   vertical scale");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see tload(1).");
}

/// 打印版本信息
///
/// 输出 tload 命令的版本号，使用 Cargo 标准格式。
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

/// 命令行参数解析器
///
/// 负责解析命令行参数并构建配置对象。
///
/// # 示例
///
/// ```
/// use tload::cli::ArgParser;
///
/// let args = vec!["tload".to_string(), "-d".to_string(), "1".to_string()];
/// let mut parser = ArgParser::new(args);
/// let config = parser.parse().unwrap();
/// assert_eq!(config.delay, 1.0);
/// ```
pub struct ArgParser {
    /// 命令行参数列表
    args: Vec<String>,

    /// 当前解析位置
    current: usize,
}

impl ArgParser {
    /// 创建新的参数解析器
    ///
    /// # 参数
    ///
    /// - `args`: 命令行参数列表（通常来自 `std::env::args()`）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::cli::ArgParser;
    ///
    /// let args = vec!["tload".to_string()];
    /// let parser = ArgParser::new(args);
    /// ```
    pub fn new(args: Vec<String>) -> Self {
        Self { args, current: 0 }
    }

    /// 查看当前参数但不移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 当前参数的引用
    /// - `None`: 没有更多参数
    pub fn peek(&self) -> Option<&String> {
        self.args.get(self.current)
    }

    /// 获取下一个参数的引用并移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 下一个参数的引用
    /// - `None`: 没有更多参数
    pub fn next_arg(&mut self) -> Option<&String> {
        let arg = self.args.get(self.current);
        if arg.is_some() {
            self.current += 1;
        }
        arg
    }

    /// 检查是否还有更多参数
    ///
    /// # 返回值
    ///
    /// - `true`: 还有参数可以读取
    /// - `false`: 已经到达参数列表末尾
    pub fn has_more(&self) -> bool {
        self.current < self.args.len()
    }

    /// 解析延迟参数
    ///
    /// # 参数
    ///
    /// - `value`: 延迟值字符串
    ///
    /// # 返回值
    ///
    /// - `Ok(f64)`: 解析成功的延迟值
    /// - `Err(String)`: 解析失败，包含错误信息
    fn parse_delay(value: &str) -> Result<f64, String> {
        let delay = value
            .parse::<f64>()
            .map_err(|_| format!("Invalid delay value: {}", value))?;

        Config::validate_delay(delay)?;
        Ok(delay)
    }

    /// 解析缩放参数
    ///
    /// # 参数
    ///
    /// - `value`: 缩放值字符串
    ///
    /// # 返回值
    ///
    /// - `Ok(u32)`: 解析成功的缩放值
    /// - `Err(String)`: 解析失败，包含错误信息
    fn parse_scale(value: &str) -> Result<u32, String> {
        let scale = value
            .parse::<u32>()
            .map_err(|_| format!("Invalid scale value: {}", value))?;

        Config::validate_scale(Some(scale))?;
        Ok(scale)
    }

    /// 解析 TTY 参数
    ///
    /// # 参数
    ///
    /// - `value`: TTY 设备路径
    ///
    /// # 返回值
    ///
    /// - `Ok(String)`: 有效的 TTY 路径
    /// - `Err(String)`: 无效的 TTY 路径
    fn parse_tty(value: &str) -> Result<String, String> {
        // 基本验证：不能为空
        if value.is_empty() {
            return Err("TTY path cannot be empty".to_string());
        }

        Ok(value.to_string())
    }

    /// 解析短选项
    ///
    /// # 参数
    ///
    /// - `builder`: 配置构建器
    ///
    /// # 返回值
    ///
    /// - `Ok(ConfigBuilder)`: 解析成功，返回更新后的构建器
    /// - `Err(String)`: 解析失败，包含错误信息
    ///
    /// # 支持的短选项
    ///
    /// - `-d <seconds>`: 设置更新延迟
    /// - `-s <num>`: 设置垂直缩放
    /// - `-h`: 显示帮助
    /// - `-V`: 显示版本
    fn parse_short_option(&mut self, mut builder: ConfigBuilder) -> Result<ConfigBuilder, String> {
        let arg = self
            .next_arg()
            .ok_or_else(|| "Expected option".to_string())?;

        if !arg.starts_with('-') || arg.len() < 2 {
            return Err(format!(
                "Invalid option '{}': options must start with '-'",
                arg
            ));
        }

        // 检查是否是长选项（以 -- 开头）
        if arg.starts_with("--") {
            return Err(format!(
                "Invalid option '{}': use parse_long_option() for long options",
                arg
            ));
        }

        // 处理单个短选项（如 -d）
        let option_char = arg.chars().nth(1).unwrap();

        match option_char {
            'd' => {
                // -d <seconds>: 设置更新延迟
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -d requires an argument".to_string())?;
                let delay = Self::parse_delay(value)?;
                builder = builder.delay(delay);
                Ok(builder)
            }
            's' => {
                // -s <num>: 设置垂直缩放
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -s requires an argument".to_string())?;
                let scale = Self::parse_scale(value)?;
                builder = builder.scale(Some(scale));
                Ok(builder)
            }
            'h' => {
                // -h: 显示帮助
                Err("help".to_string())
            }
            'V' => {
                // -V: 显示版本
                Err("version".to_string())
            }
            _ => Err(format!(
                "Unknown option '-{}'. Use --help to see available options.",
                option_char
            )),
        }
    }

    /// 解析长选项
    ///
    /// # 参数
    ///
    /// - `builder`: 配置构建器
    ///
    /// # 返回值
    ///
    /// - `Ok(ConfigBuilder)`: 解析成功，返回更新后的构建器
    /// - `Err(String)`: 解析失败，包含错误信息
    ///
    /// # 支持的长选项
    ///
    /// - `--delay=<seconds>` 或 `--delay <seconds>`: 设置更新延迟
    /// - `--scale=<num>` 或 `--scale <num>`: 设置垂直缩放
    /// - `--help`: 显示帮助
    /// - `--version`: 显示版本
    fn parse_long_option(&mut self, mut builder: ConfigBuilder) -> Result<ConfigBuilder, String> {
        let arg = self
            .next_arg()
            .ok_or_else(|| "Expected option".to_string())?;

        if !arg.starts_with("--") || arg.len() < 3 {
            return Err(format!("Invalid long option '{}': long options must start with '--' and have at least one character", arg));
        }

        // 分离选项名和值（处理 --option=value 格式）
        let (option_name, option_value) = if let Some(eq_pos) = arg.find('=') {
            (&arg[2..eq_pos], Some(&arg[eq_pos + 1..]))
        } else {
            (&arg[2..], None)
        };

        match option_name {
            "delay" => {
                // --delay=<seconds> 或 --delay <seconds>
                let value = if let Some(v) = option_value {
                    v
                } else {
                    self.next_arg()
                        .ok_or_else(|| "Option --delay requires an argument".to_string())?
                };
                let delay = Self::parse_delay(value)?;
                builder = builder.delay(delay);
                Ok(builder)
            }
            "scale" => {
                // --scale=<num> 或 --scale <num>
                let value = if let Some(v) = option_value {
                    v
                } else {
                    self.next_arg()
                        .ok_or_else(|| "Option --scale requires an argument".to_string())?
                };
                let scale = Self::parse_scale(value)?;
                builder = builder.scale(Some(scale));
                Ok(builder)
            }
            "help" => {
                // --help: 显示帮助
                if option_value.is_some() {
                    return Err("Option --help does not take an argument".to_string());
                }
                Err("help".to_string())
            }
            "version" => {
                // --version: 显示版本
                if option_value.is_some() {
                    return Err("Option --version does not take an argument".to_string());
                }
                Err("version".to_string())
            }
            _ => Err(format!(
                "Unknown option '--{}'. Use --help to see available options.",
                option_name
            )),
        }
    }

    /// 解析所有命令行参数
    ///
    /// 这是主要的解析入口点，整合所有解析逻辑。
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 成功解析的配置对象
    /// - `Err(String)`: 解析失败，包含错误信息
    ///
    /// # 解析流程
    ///
    /// 1. 创建默认配置构建器
    /// 2. 跳过程序名（第一个参数）
    /// 3. 循环处理所有参数：
    ///    - 识别短选项（以 `-` 开头，不是 `--`）
    ///    - 识别长选项（以 `--` 开头）
    ///    - 识别 TTY 参数（位置参数）
    /// 4. 验证配置有效性
    /// 5. 返回最终配置
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::cli::ArgParser;
    ///
    /// let args = vec![
    ///     "tload".to_string(),
    ///     "-d".to_string(),
    ///     "1".to_string(),
    ///     "-s".to_string(),
    ///     "5".to_string()
    /// ];
    /// let mut parser = ArgParser::new(args);
    /// let config = parser.parse().unwrap();
    /// assert_eq!(config.delay, 1.0);
    /// assert_eq!(config.scale, Some(5));
    /// ```
    pub fn parse(&mut self) -> Result<Config, String> {
        // 创建配置构建器
        let mut builder = ConfigBuilder::new();

        // 跳过程序名（第一个参数）
        if self.has_more() {
            self.next_arg();
        }

        // 循环处理所有参数
        while self.has_more() {
            let arg = self
                .peek()
                .ok_or_else(|| "Unexpected end of arguments".to_string())?;

            // 检查是否是长选项
            if arg.starts_with("--") {
                // 解析长选项
                match self.parse_long_option(builder) {
                    Ok(b) => {
                        builder = b;
                        continue;
                    }
                    Err(e) if e == "help" || e == "version" => {
                        // 帮助和版本信息是特殊情况，直接返回错误让调用者处理
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                }
            }

            // 检查是否是短选项
            if arg.starts_with('-') && arg != "-" {
                // 解析短选项
                match self.parse_short_option(builder) {
                    Ok(b) => {
                        builder = b;
                        continue;
                    }
                    Err(e) if e == "help" || e == "version" => {
                        // 帮助和版本信息是特殊情况，直接返回错误让调用者处理
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                }
            }

            // 如果不是选项，说明是 TTY 参数
            let tty_arg = self.next_arg().unwrap();
            let tty = Self::parse_tty(tty_arg)?;
            builder = builder.tty(Some(tty));
        }

        // 构建并验证配置
        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ArgParser 基础功能测试
    #[test]
    fn test_parser_new() {
        let args = vec!["tload".to_string()];
        let parser = ArgParser::new(args);
        assert_eq!(parser.current, 0);
        assert!(parser.has_more());
    }

    #[test]
    fn test_peek() {
        let args = vec!["tload".to_string(), "-d".to_string()];
        let parser = ArgParser::new(args);
        assert_eq!(parser.peek(), Some(&"tload".to_string()));
        assert_eq!(parser.peek(), Some(&"tload".to_string())); // peek 不移动位置
    }

    #[test]
    fn test_next_arg() {
        let args = vec!["tload".to_string(), "-d".to_string()];
        let mut parser = ArgParser::new(args);
        assert_eq!(parser.next_arg(), Some(&"tload".to_string()));
        assert_eq!(parser.next_arg(), Some(&"-d".to_string()));
        assert_eq!(parser.next_arg(), None);
    }

    #[test]
    fn test_has_more() {
        let args = vec!["tload".to_string()];
        let mut parser = ArgParser::new(args);
        assert!(parser.has_more());
        parser.next_arg();
        assert!(!parser.has_more());
    }

    // parse() 方法测试
    #[test]
    fn test_parse_no_args() {
        let args = vec!["tload".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 2.0); // 默认值
        assert_eq!(config.scale, None);
        assert_eq!(config.tty, None);
    }

    #[test]
    fn test_parse_delay_short() {
        let args = vec!["tload".to_string(), "-d".to_string(), "1.5".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 1.5);
    }

    #[test]
    fn test_parse_delay_long() {
        let args = vec![
            "tload".to_string(),
            "--delay".to_string(),
            "2.5".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 2.5);
    }

    #[test]
    fn test_parse_delay_long_with_equals() {
        let args = vec!["tload".to_string(), "--delay=3.5".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 3.5);
    }

    #[test]
    fn test_parse_scale_short() {
        let args = vec!["tload".to_string(), "-s".to_string(), "10".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.scale, Some(10));
    }

    #[test]
    fn test_parse_scale_long() {
        let args = vec!["tload".to_string(), "--scale".to_string(), "5".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.scale, Some(5));
    }

    #[test]
    fn test_parse_scale_long_with_equals() {
        let args = vec!["tload".to_string(), "--scale=15".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.scale, Some(15));
    }

    #[test]
    fn test_parse_tty() {
        let args = vec!["tload".to_string(), "/dev/tty1".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.tty, Some("/dev/tty1".to_string()));
    }

    #[test]
    fn test_parse_combined() {
        let args = vec![
            "tload".to_string(),
            "-d".to_string(),
            "1.0".to_string(),
            "-s".to_string(),
            "5".to_string(),
            "/dev/tty2".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 1.0);
        assert_eq!(config.scale, Some(5));
        assert_eq!(config.tty, Some("/dev/tty2".to_string()));
    }

    #[test]
    fn test_parse_combined_long_options() {
        let args = vec![
            "tload".to_string(),
            "--delay=0.5".to_string(),
            "--scale=20".to_string(),
            "/dev/tty3".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 0.5);
        assert_eq!(config.scale, Some(20));
        assert_eq!(config.tty, Some("/dev/tty3".to_string()));
    }

    #[test]
    fn test_parse_mixed_options() {
        let args = vec![
            "tload".to_string(),
            "-d".to_string(),
            "1.5".to_string(),
            "--scale=10".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 1.5);
        assert_eq!(config.scale, Some(10));
    }

    // 无效参数测试
    #[test]
    fn test_parse_invalid_delay_zero() {
        let args = vec!["tload".to_string(), "-d".to_string(), "0".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_parse_invalid_delay_negative() {
        let args = vec!["tload".to_string(), "-d".to_string(), "-1".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_parse_invalid_delay_not_number() {
        let args = vec!["tload".to_string(), "-d".to_string(), "abc".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid delay value"));
    }

    #[test]
    fn test_parse_invalid_scale_zero() {
        let args = vec!["tload".to_string(), "-s".to_string(), "0".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_parse_invalid_scale_not_number() {
        let args = vec!["tload".to_string(), "-s".to_string(), "xyz".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid scale value"));
    }

    #[test]
    fn test_parse_missing_delay_value() {
        let args = vec!["tload".to_string(), "-d".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    #[test]
    fn test_parse_missing_scale_value() {
        let args = vec!["tload".to_string(), "-s".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    // 帮助和版本测试
    #[test]
    fn test_parse_help_short() {
        let args = vec!["tload".to_string(), "-h".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "help");
    }

    #[test]
    fn test_parse_help_long() {
        let args = vec!["tload".to_string(), "--help".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "help");
    }

    #[test]
    fn test_parse_version_short() {
        let args = vec!["tload".to_string(), "-V".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "version");
    }

    #[test]
    fn test_parse_version_long() {
        let args = vec!["tload".to_string(), "--version".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "version");
    }

    // 未知选项测试
    #[test]
    fn test_parse_unknown_short_option() {
        let args = vec!["tload".to_string(), "-x".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown option"));
    }

    #[test]
    fn test_parse_unknown_long_option() {
        let args = vec!["tload".to_string(), "--unknown".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown option"));
    }

    // 边界情况测试
    #[test]
    fn test_parse_empty_tty() {
        let args = vec!["tload".to_string(), "".to_string()];
        let mut parser = ArgParser::new(args);
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot be empty"));
    }

    #[test]
    fn test_parse_very_small_delay() {
        let args = vec!["tload".to_string(), "-d".to_string(), "0.001".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.delay, 0.001);
    }

    #[test]
    fn test_parse_very_large_scale() {
        let args = vec!["tload".to_string(), "-s".to_string(), "1000".to_string()];
        let mut parser = ArgParser::new(args);
        let config = parser.parse().unwrap();
        assert_eq!(config.scale, Some(1000));
    }

    // 辅助函数测试
    #[test]
    fn test_parse_delay_valid() {
        assert!(ArgParser::parse_delay("1.5").is_ok());
        assert_eq!(ArgParser::parse_delay("2.0").unwrap(), 2.0);
    }

    #[test]
    fn test_parse_delay_invalid() {
        assert!(ArgParser::parse_delay("0").is_err());
        assert!(ArgParser::parse_delay("-1").is_err());
        assert!(ArgParser::parse_delay("abc").is_err());
    }

    #[test]
    fn test_parse_scale_valid() {
        assert!(ArgParser::parse_scale("5").is_ok());
        assert_eq!(ArgParser::parse_scale("10").unwrap(), 10);
    }

    #[test]
    fn test_parse_scale_invalid() {
        assert!(ArgParser::parse_scale("0").is_err());
        assert!(ArgParser::parse_scale("xyz").is_err());
    }

    #[test]
    fn test_parse_tty_valid() {
        assert!(ArgParser::parse_tty("/dev/tty1").is_ok());
        assert_eq!(
            ArgParser::parse_tty("/dev/tty2").unwrap(),
            "/dev/tty2".to_string()
        );
    }

    #[test]
    fn test_parse_tty_invalid() {
        assert!(ArgParser::parse_tty("").is_err());
    }

    // print_help 和 print_version 测试
    #[test]
    fn test_print_help_no_panic() {
        // 验证函数可以正常调用而不 panic
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        // 验证函数可以正常调用而不 panic
        print_version();
    }
}
