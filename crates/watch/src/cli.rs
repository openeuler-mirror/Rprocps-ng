//! 命令行参数解析
//!
//! 本模块负责解析命令行参数并构建配置对象。
//! 支持所有 watch 命令的选项，包括：
//! - 时间间隔控制（-n, --interval, -p, --precise）
//! - 显示选项（-t, --no-title, -w, --no-wrap）
//! - 差异检测（-d, --differences）
//! - 退出条件（-e, --errexit, -g, --chgexit, -q, --equexit）
//! - 其他选项（-b, --beep, -c, --color, -x, --exec 等）

use crate::types::{ColorMode, Config, DiffMode, ExitCondition};

/// 命令行参数解析器
///
/// 负责解析命令行参数并构建配置对象。
///
/// # 示例
///
/// ```
/// use watch::cli::ArgParser;
///
/// let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string(), "date".to_string()];
/// let mut parser = ArgParser::new(args);
/// // 解析参数...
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
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let parser = ArgParser::new(args);
    /// ```
    pub fn new(args: Vec<String>) -> Self {
        Self {
            args,
            current: 0,
        }
    }

    /// 查看当前参数但不移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 当前参数的引用
    /// - `None`: 没有更多参数
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let parser = ArgParser::new(args);
    /// assert_eq!(parser.peek(), Some(&"watch".to_string()));
    /// ```
    pub fn peek(&self) -> Option<&String> {
        self.args.get(self.current)
    }

    /// 获取下一个参数的引用并移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 下一个参数的引用
    /// - `None`: 没有更多参数
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
    /// assert_eq!(parser.next_arg(), Some(&"date".to_string()));
    /// assert_eq!(parser.next_arg(), None);
    /// ```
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
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert!(parser.has_more());
    /// parser.next();
    /// assert!(!parser.has_more());
    /// ```
    pub fn has_more(&self) -> bool {
        self.current < self.args.len()
    }

    /// 获取当前位置
    ///
    /// # 返回值
    ///
    /// 当前解析位置的索引
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert_eq!(parser.position(), 0);
    /// parser.next();
    /// assert_eq!(parser.position(), 1);
    /// ```
    pub fn position(&self) -> usize {
        self.current
    }

    /// 重置解析器到指定位置
    ///
    /// # 参数
    ///
    /// - `pos`: 要设置的位置
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// parser.next();
    /// parser.next();
    /// parser.reset(0);
    /// assert_eq!(parser.position(), 0);
    /// ```
    pub fn reset(&mut self, pos: usize) {
        self.current = pos;
    }

    /// 解析短选项
    ///
    /// # 参数
    ///
    /// - `config`: 要更新的配置对象
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 解析成功
    /// - `Err(String)`: 解析失败，包含错误信息
    ///
    /// # 支持的短选项
    ///
    /// - `-n <seconds>`: 设置更新间隔
    /// - `-p`: 启用精确计时
    /// - `-t`: 禁用标题栏
    /// - `-w`: 禁用换行
    /// - `-x`: 使用 exec 模式
    /// - `-c`: 启用颜色
    /// - `-C`: 启用颜色（同 -c）
    /// - `-d`: 启用差异高亮（永久模式）
    /// - `-e`: 命令错误时退出
    /// - `-g`: 输出变化时退出
    /// - `-q <seconds>`: 输出不变时退出
    /// - `-b`: 输出变化时蜂鸣
    /// - `-r`: 禁用 exec 模式
    /// - `-h`: 显示帮助
    /// - `-v`: 显示版本
    pub fn parse_short_option(&mut self, config: &mut Config) -> Result<(), String> {
        let arg = self.next_arg()
            .ok_or_else(|| "Expected option".to_string())?;
        
        if !arg.starts_with('-') || arg.len() < 2 {
            return Err(format!("Invalid option: {}", arg));
        }

        // 检查是否是长选项（以 -- 开头）
        if arg.starts_with("--") {
            return Err(format!("Invalid option: {}", arg));
        }

        // 处理单个短选项（如 -n）
        let option_char = arg.chars().nth(1).unwrap();
        
        match option_char {
            'n' => {
                // -n <seconds>: 设置更新间隔
                let value = self.next_arg()
                    .ok_or_else(|| "Option -n requires an argument".to_string())?;
                let interval = value.parse::<f64>()
                    .map_err(|_| format!("Invalid interval value: {}", value))?;
                if interval <= 0.0 {
                    return Err("Interval must be positive".to_string());
                }
                config.interval = interval;
                Ok(())
            }
            'p' => {
                // -p: 启用精确计时
                config.precise = true;
                Ok(())
            }
            't' => {
                // -t: 禁用标题栏
                config.show_title = false;
                Ok(())
            }
            'w' => {
                // -w: 禁用换行
                config.wrap = false;
                Ok(())
            }
            'x' => {
                // -x: 使用 exec 模式
                config.use_exec = true;
                Ok(())
            }
            'c' | 'C' => {
                // -c/-C: 启用颜色
                config.color_mode = ColorMode::Always;
                Ok(())
            }
            'd' => {
                // -d: 启用差异高亮（永久模式）
                config.diff_mode = Some(DiffMode::Permanent);
                Ok(())
            }
            'e' => {
                // -e: 命令错误时退出
                config.exit_condition = ExitCondition::OnError;
                Ok(())
            }
            'g' => {
                // -g: 输出变化时退出
                config.exit_condition = ExitCondition::OnChange;
                Ok(())
            }
            'q' => {
                // -q <cycles>: 输出不变时退出
                let value = self.next_arg()
                    .ok_or_else(|| "Option -q requires an argument".to_string())?;
                let cycles = value.parse::<usize>()
                    .map_err(|_| format!("Invalid equexit value: {}", value))?;
                if cycles == 0 {
                    return Err("Equexit cycles must be positive".to_string());
                }
                config.exit_condition = ExitCondition::OnNoChange(cycles);
                Ok(())
            }
            'b' => {
                // -b: 输出变化时蜂鸣
                config.beep_on_error = true;
                Ok(())
            }
            'r' => {
                // -r: 禁用终端大小改变时重新运行
                config.rerun_on_resize = false;
                Ok(())
            }
            'h' => {
                // -h: 显示帮助
                Err("help".to_string())
            }
            'v' => {
                // -v: 显示版本
                Err("version".to_string())
            }
            _ => {
                Err(format!("Unknown option: -{}", option_char))
            }
        }
    }
}

impl Iterator for ArgParser {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let arg = self.args.get(self.current).cloned();
        if arg.is_some() {
            self.current += 1;
        }
        arg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let parser = ArgParser::new(args.clone());
        assert_eq!(parser.position(), 0);
        assert!(parser.has_more());
    }

    #[test]
    fn test_peek() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let parser = ArgParser::new(args);
        
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        // peek 不应该移动位置
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 0);
    }

    #[test]
    fn test_peek_empty() {
        let args: Vec<String> = vec![];
        let parser = ArgParser::new(args);
        assert_eq!(parser.peek(), None);
    }

    #[test]
    fn test_next_arg() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 1);
        assert_eq!(parser.next_arg(), Some(&"date".to_string()));
        assert_eq!(parser.position(), 2);
        assert_eq!(parser.next_arg(), None);
        assert_eq!(parser.position(), 2);
    }

    #[test]
    fn test_next_arg_empty() {
        let args: Vec<String> = vec![];
        let mut parser = ArgParser::new(args);
        assert_eq!(parser.next_arg(), None);
    }

    #[test]
    fn test_has_more() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert!(parser.has_more());
        parser.next_arg();
        assert!(parser.has_more());
        parser.next_arg();
        assert!(!parser.has_more());
    }

    #[test]
    fn test_has_more_empty() {
        let args: Vec<String> = vec![];
        let parser = ArgParser::new(args);
        assert!(!parser.has_more());
    }

    #[test]
    fn test_position() {
        let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert_eq!(parser.position(), 0);
        parser.next_arg();
        assert_eq!(parser.position(), 1);
        parser.next_arg();
        assert_eq!(parser.position(), 2);
    }

    #[test]
    fn test_reset() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        parser.next_arg();
        parser.next_arg();
        assert_eq!(parser.position(), 2);
        
        parser.reset(0);
        assert_eq!(parser.position(), 0);
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
    }

    #[test]
    fn test_peek_and_next_combination() {
        let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string()];
        let mut parser = ArgParser::new(args);
        
        // peek 不移动位置
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 0);
        
        // next_arg 移动位置
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 1);
        
        // 再次 peek
        assert_eq!(parser.peek(), Some(&"-n".to_string()));
        assert_eq!(parser.position(), 1);
    }

    #[test]
    fn test_multiple_resets() {
        let args = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let mut parser = ArgParser::new(args);
        
        parser.next_arg(); // pos = 1
        parser.reset(2);
        assert_eq!(parser.position(), 2);
        assert_eq!(parser.peek(), Some(&"c".to_string()));
        
        parser.reset(0);
        assert_eq!(parser.position(), 0);
        assert_eq!(parser.peek(), Some(&"a".to_string()));
    }

    #[test]
    fn test_single_argument() {
        let args = vec!["watch".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert!(parser.has_more());
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert!(!parser.has_more());
        assert_eq!(parser.next_arg(), None);
    }

    // parse_short_option 测试
    #[test]
    fn test_parse_short_option_interval() {
        let args = vec!["-n".to_string(), "1.5".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.interval, 1.5);
    }

    #[test]
    fn test_parse_short_option_interval_missing_value() {
        let args = vec!["-n".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    #[test]
    fn test_parse_short_option_interval_invalid_value() {
        let args = vec!["-n".to_string(), "abc".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid interval"));
    }

    #[test]
    fn test_parse_short_option_interval_negative() {
        let args = vec!["-n".to_string(), "-1".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("positive"));
    }

    #[test]
    fn test_parse_short_option_precise() {
        let args = vec!["-p".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(config.precise);
    }

    #[test]
    fn test_parse_short_option_no_title() {
        let args = vec!["-t".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(!config.show_title);
    }

    #[test]
    fn test_parse_short_option_no_wrap() {
        let args = vec!["-w".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(!config.wrap);
    }

    #[test]
    fn test_parse_short_option_exec() {
        let args = vec!["-x".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(config.use_exec);
    }

    #[test]
    fn test_parse_short_option_color_c() {
        let args = vec!["-c".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_parse_short_option_color_upper_c() {
        let args = vec!["-C".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_parse_short_option_differences() {
        let args = vec!["-d".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_parse_short_option_errexit() {
        let args = vec!["-e".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnError);
    }

    #[test]
    fn test_parse_short_option_chgexit() {
        let args = vec!["-g".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnChange);
    }

    #[test]
    fn test_parse_short_option_equexit() {
        let args = vec!["-q".to_string(), "5".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
    }

    #[test]
    fn test_parse_short_option_equexit_missing_value() {
        let args = vec!["-q".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    #[test]
    fn test_parse_short_option_equexit_invalid_value() {
        let args = vec!["-q".to_string(), "abc".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid equexit"));
    }

    #[test]
    fn test_parse_short_option_equexit_zero() {
        let args = vec!["-q".to_string(), "0".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("positive"));
    }

    #[test]
    fn test_parse_short_option_beep() {
        let args = vec!["-b".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(config.beep_on_error);
    }

    #[test]
    fn test_parse_short_option_no_rerun() {
        let args = vec!["-r".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        assert!(parser.parse_short_option(&mut config).is_ok());
        assert!(!config.rerun_on_resize);
    }

    #[test]
    fn test_parse_short_option_help() {
        let args = vec!["-h".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "help");
    }

    #[test]
    fn test_parse_short_option_version() {
        let args = vec!["-v".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "version");
    }

    #[test]
    fn test_parse_short_option_unknown() {
        let args = vec!["-z".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown option"));
    }

    #[test]
    fn test_parse_short_option_invalid_format() {
        let args = vec!["--long".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();
        
        let result = parser.parse_short_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid option"));
    }
}
