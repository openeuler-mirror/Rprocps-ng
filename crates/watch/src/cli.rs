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
use clap::{Arg, ArgAction, Command};

/// 构建 clap 命令行解析器
///
/// 创建并配置 Command 实例，定义所有支持的选项和参数。
///
/// # 返回值
///
/// 返回配置好的 Command 实例
///
/// # 示例
///
/// ```
/// use watch::cli::build_cli;
///
/// let cli = build_cli();
/// let matches = cli.get_matches_from(vec!["watch", "-n", "1", "date"]);
/// ```
pub fn build_cli() -> Command {
    Command::new("watch")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Execute a program periodically, showing output fullscreen")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("interval")
                .short('n')
                .long("interval")
                .value_name("secs")
                .help("seconds to wait between updates")
                .value_parser(clap::value_parser!(f64))
        )
        .arg(
            Arg::new("precise")
                .short('p')
                .long("precise")
                .help("attempt run command in precise intervals")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("no-title")
                .short('t')
                .long("no-title")
                .help("turn off header")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("no-wrap")
                .short('w')
                .long("no-wrap")
                .help("turn off line wrapping")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("exec")
                .short('x')
                .long("exec")
                .help("pass command to exec instead of \"sh -c\"")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("color")
                .short('c')
                .long("color")
                .help("interpret ANSI color and style sequences")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("no-color")
                .short('C')
                .long("no-color")
                .help("do not interpret ANSI color and style sequences")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("differences")
                .short('d')
                .long("differences")
                .value_name("permanent")
                .help("highlight changes between updates")
                .num_args(0..=1)
                .require_equals(true)
                .default_missing_value("permanent")
        )
        .arg(
            Arg::new("errexit")
                .short('e')
                .long("errexit")
                .help("exit if command has a non-zero exit")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("chgexit")
                .short('g')
                .long("chgexit")
                .help("exit when output from command changes")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("equexit")
                .short('q')
                .long("equexit")
                .value_name("cycles")
                .help("exit when output from command does not change")
                .value_parser(clap::value_parser!(usize))
        )
        .arg(
            Arg::new("beep")
                .short('b')
                .long("beep")
                .help("beep if command has a non-zero exit")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("no-rerun")
                .short('r')
                .long("no-rerun")
                .help("do not rerun program on window resize")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .help("display this help and exit")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("version")
                .short('v')
                .long("version")
                .help("output version information and exit")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("command")
                .required_unless_present_any(["help", "version"])
                .num_args(1..)
                .help("command to execute")
                .trailing_var_arg(true)
        )
}

/// 解析命令行参数并构建配置
///
/// # 参数
///
/// - `args`: 命令行参数迭代器
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(String)`: 解析错误或特殊情况（help/version）
///
/// # 示例
///
/// ```
/// use watch::cli::parse_args;
///
/// let args = vec!["watch", "-n", "1", "date"];
/// let config = parse_args(args).unwrap();
/// assert_eq!(config.interval, 1.0);
/// ```
pub fn parse_args<I, T>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = build_cli();
    
    let matches = match cli.try_get_matches_from(args) {
        Ok(m) => m,
        Err(e) => {
            return Err(e.to_string());
        }
    };
    
    // 检查帮助和版本标志
    if matches.get_flag("help") {
        return Err("help".to_string());
    }
    
    if matches.get_flag("version") {
        return Err("version".to_string());
    }
    
    // 从 matches 构建配置
    Config::from_matches(&matches)
}

/// 打印帮助信息
///
/// 输出 watch 命令的使用说明、选项列表和示例。
/// 格式与 procps-ng watch 命令保持一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" watch [options] command");
    println!();
    println!("Options:");
    println!("  -b, --beep             beep if command has a non-zero exit");
    println!("  -c, --color            interpret ANSI color and style sequences");
    println!("  -C, --no-color         do not interpret ANSI color and style sequences");
    println!("  -d, --differences[=<permanent>]");
    println!("                         highlight changes between updates");
    println!("  -e, --errexit          exit if command has a non-zero exit");
    println!("  -g, --chgexit          exit when output from command changes");
    println!("  -q, --equexit <cycles>");
    println!("                         exit when output from command does not change");
    println!("  -n, --interval <secs>  seconds to wait between updates");
    println!("  -p, --precise          attempt run command in precise intervals");
    println!("  -r, --no-rerun         do not rerun program on window resize");
    println!("  -t, --no-title         turn off header");
    println!("  -w, --no-wrap          turn off line wrapping");
    println!("  -x, --exec             pass command to exec instead of \"sh -c\"");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -v, --version  output version information and exit");
    println!();
    println!("For more details see watch(1).");
}

/// 打印版本信息
///
/// 输出 watch 命令的版本号，使用 Cargo 标准格式。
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
        Self { args, current: 0 }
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

        // 处理单个短选项（如 -n）
        let option_char = arg.chars().nth(1).unwrap();

        match option_char {
            'n' => {
                // -n <seconds>: 设置更新间隔
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -n requires an argument".to_string())?;
                let interval = value
                    .parse::<f64>()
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
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -q requires an argument".to_string())?;
                let cycles = value
                    .parse::<usize>()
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
    /// - `config`: 要更新的配置对象
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 解析成功
    /// - `Err(String)`: 解析失败，包含错误信息
    ///
    /// # 支持的长选项
    ///
    /// - `--interval=<seconds>` 或 `--interval <seconds>`: 设置更新间隔
    /// - `--precise`: 启用精确计时
    /// - `--no-title`: 禁用标题栏
    /// - `--no-wrap`: 禁用换行
    /// - `--exec`: 使用 exec 模式
    /// - `--color[=<when>]`: 启用颜色（可选参数：auto/always/never）
    /// - `--no-color`: 禁用颜色
    /// - `--differences[=<mode>]`: 启用差异高亮（可选参数：permanent/cumulative）
    /// - `--errexit`: 命令错误时退出
    /// - `--chgexit`: 输出变化时退出
    /// - `--equexit=<cycles>`: 输出不变时退出
    /// - `--beep`: 输出变化时蜂鸣
    /// - `--no-rerun`: 禁用终端大小改变时重新运行
    /// - `--help`: 显示帮助
    /// - `--version`: 显示版本
    pub fn parse_long_option(&mut self, config: &mut Config) -> Result<(), String> {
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
            "interval" => {
                // --interval=<seconds> 或 --interval <seconds>
                let value = if let Some(v) = option_value {
                    v
                } else {
                    self.next_arg()
                        .ok_or_else(|| "Option --interval requires an argument".to_string())?
                };
                let interval = value
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid interval value: {}", value))?;
                if interval <= 0.0 {
                    return Err("Interval must be positive".to_string());
                }
                config.interval = interval;
                Ok(())
            }
            "precise" => {
                // --precise: 启用精确计时
                if option_value.is_some() {
                    return Err("Option --precise does not take an argument".to_string());
                }
                config.precise = true;
                Ok(())
            }
            "no-title" => {
                // --no-title: 禁用标题栏
                if option_value.is_some() {
                    return Err("Option --no-title does not take an argument".to_string());
                }
                config.show_title = false;
                Ok(())
            }
            "no-wrap" => {
                // --no-wrap: 禁用换行
                if option_value.is_some() {
                    return Err("Option --no-wrap does not take an argument".to_string());
                }
                config.wrap = false;
                Ok(())
            }
            "exec" => {
                // --exec: 使用 exec 模式
                if option_value.is_some() {
                    return Err("Option --exec does not take an argument".to_string());
                }
                config.use_exec = true;
                Ok(())
            }
            "color" => {
                // --color[=<when>]: 启用颜色（可选参数）
                let mode = if let Some(v) = option_value {
                    match v {
                        "auto" => ColorMode::Auto,
                        "always" => ColorMode::Always,
                        "never" => ColorMode::Never,
                        _ => {
                            return Err(format!(
                                "Invalid color mode '{}'. Valid values: auto, always, never",
                                v
                            ))
                        }
                    }
                } else {
                    ColorMode::Always
                };
                config.color_mode = mode;
                Ok(())
            }
            "no-color" => {
                // --no-color: 禁用颜色
                if option_value.is_some() {
                    return Err("Option --no-color does not take an argument".to_string());
                }
                config.color_mode = ColorMode::Never;
                Ok(())
            }
            "differences" => {
                // --differences[=<mode>]: 启用差异高亮（可选参数）
                let mode = if let Some(v) = option_value {
                    match v {
                        "permanent" => DiffMode::Permanent,
                        "cumulative" => DiffMode::Permanent, // cumulative 是 permanent 的别名
                        _ => return Err(format!("Invalid differences mode '{}'. Valid values: permanent, temporary, cumulative", v)),
                    }
                } else {
                    DiffMode::Permanent
                };
                config.diff_mode = Some(mode);
                Ok(())
            }
            "errexit" => {
                // --errexit: 命令错误时退出
                if option_value.is_some() {
                    return Err("Option --errexit does not take an argument".to_string());
                }
                config.exit_condition = ExitCondition::OnError;
                Ok(())
            }
            "chgexit" => {
                // --chgexit: 输出变化时退出
                if option_value.is_some() {
                    return Err("Option --chgexit does not take an argument".to_string());
                }
                config.exit_condition = ExitCondition::OnChange;
                Ok(())
            }
            "equexit" => {
                // --equexit=<cycles>: 输出不变时退出
                let value = option_value
                    .ok_or_else(|| "Option --equexit requires an argument".to_string())?;
                let cycles = value
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid equexit value: {}", value))?;
                if cycles == 0 {
                    return Err("Equexit cycles must be positive".to_string());
                }
                config.exit_condition = ExitCondition::OnNoChange(cycles);
                Ok(())
            }
            "beep" => {
                // --beep: 输出变化时蜂鸣
                if option_value.is_some() {
                    return Err("Option --beep does not take an argument".to_string());
                }
                config.beep_on_error = true;
                Ok(())
            }
            "no-rerun" => {
                // --no-rerun: 禁用终端大小改变时重新运行
                if option_value.is_some() {
                    return Err("Option --no-rerun does not take an argument".to_string());
                }
                config.rerun_on_resize = false;
                Ok(())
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
    /// 1. 创建默认配置
    /// 2. 跳过程序名（第一个参数）
    /// 3. 循环处理所有参数：
    ///    - 识别短选项（以 `-` 开头，不是 `--`）
    ///    - 识别长选项（以 `--` 开头）
    ///    - 识别命令开始位置
    /// 4. 提取命令
    /// 5. 验证配置有效性
    /// 6. 返回最终配置
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec![
    ///     "watch".to_string(),
    ///     "-n".to_string(),
    ///     "1".to_string(),
    ///     "-t".to_string(),
    ///     "date".to_string()
    /// ];
    /// let mut parser = ArgParser::new(args);
    /// let config = parser.parse().unwrap();
    /// assert_eq!(config.interval, 1.0);
    /// assert!(!config.show_title);
    /// assert_eq!(config.command, vec!["date".to_string()]);
    /// ```
    pub fn parse(&mut self) -> Result<Config, String> {
        // 创建默认配置
        let mut config = Config::new();

        // 跳过程序名（第一个参数）
        if self.has_more() {
            self.next_arg();
        }

        // 循环处理所有参数，直到遇到命令
        while self.has_more() {
            let arg = self
                .peek()
                .ok_or_else(|| "Unexpected end of arguments".to_string())?;

            // 检查是否是 -- 分隔符（命令开始）
            if arg == "--" {
                break;
            }

            // 检查是否是长选项
            if arg.starts_with("--") {
                // 解析长选项
                match self.parse_long_option(&mut config) {
                    Ok(()) => continue,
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
                match self.parse_short_option(&mut config) {
                    Ok(()) => continue,
                    Err(e) if e == "help" || e == "version" => {
                        // 帮助和版本信息是特殊情况，直接返回错误让调用者处理
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                }
            }

            // 如果不是选项，说明命令开始了
            break;
        }

        // 提取命令
        config.command = self.extract_command()?;

        // 验证配置有效性
        config.validate()?;

        Ok(config)
    }

    /// 提取命令参数
    ///
    /// 从参数列表中提取要执行的命令及其参数。
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<String>)`: 成功提取的命令和参数列表
    /// - `Err(String)`: 提取失败，包含错误信息
    ///
    /// # 处理规则
    ///
    /// 1. 如果遇到 `--` 分隔符，之后的所有参数都作为命令
    /// 2. 如果没有 `--`，第一个非选项参数（不以 `-` 开头）开始作为命令
    /// 3. 命令不能为空
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// // 使用 -- 分隔符
    /// let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string(),
    ///                 "--".to_string(), "echo".to_string(), "hello".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// parser.next_arg(); // skip "watch"
    /// parser.next_arg(); // skip "-n"
    /// parser.next_arg(); // skip "1"
    /// let command = parser.extract_command().unwrap();
    /// assert_eq!(command, vec!["echo".to_string(), "hello".to_string()]);
    /// ```
    pub fn extract_command(&mut self) -> Result<Vec<String>, String> {
        let mut command = Vec::new();

        // 获取第一个参数
        if let Some(arg) = self.next_arg() {
            // 检查是否是 -- 分隔符
            if arg == "--" {
                // -- 之后的所有参数都是命令
                while let Some(cmd_arg) = self.next_arg() {
                    command.push(cmd_arg.clone());
                }
            } else if arg.starts_with('-') && arg != "-" {
                // 如果是选项（以 - 开头但不是单独的 -），这是一个错误
                return Err(format!("Unexpected option '{}' after command. All options must come before the command.", arg));
            } else {
                // 这是命令的一部分
                command.push(arg.clone());

                // 找到第一个非选项参数后，后续所有参数都是命令的一部分
                while let Some(cmd_arg) = self.next_arg() {
                    command.push(cmd_arg.clone());
                }
            }
        }

        // 验证命令不为空
        if command.is_empty() {
            return Err("No command specified. Usage: watch [options] <command>".to_string());
        }

        Ok(command)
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

    // parse_long_option 测试
    #[test]
    fn test_parse_long_option_interval_with_equals() {
        let args = vec!["--interval=1.5".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.interval, 1.5);
    }

    #[test]
    fn test_parse_long_option_interval_with_space() {
        let args = vec!["--interval".to_string(), "2.5".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.interval, 2.5);
    }

    #[test]
    fn test_parse_long_option_interval_missing_value() {
        let args = vec!["--interval".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    #[test]
    fn test_parse_long_option_interval_invalid_value() {
        let args = vec!["--interval=abc".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid interval"));
    }

    #[test]
    fn test_parse_long_option_interval_negative() {
        let args = vec!["--interval=-1".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("positive"));
    }

    #[test]
    fn test_parse_long_option_precise() {
        let args = vec!["--precise".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(config.precise);
    }

    #[test]
    fn test_parse_long_option_no_title() {
        let args = vec!["--no-title".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(!config.show_title);
    }

    #[test]
    fn test_parse_long_option_no_wrap() {
        let args = vec!["--no-wrap".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(!config.wrap);
    }

    #[test]
    fn test_parse_long_option_exec() {
        let args = vec!["--exec".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(config.use_exec);
    }

    #[test]
    fn test_parse_long_option_color_default() {
        let args = vec!["--color".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_parse_long_option_color_auto() {
        let args = vec!["--color=auto".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Auto);
    }

    #[test]
    fn test_parse_long_option_color_always() {
        let args = vec!["--color=always".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_parse_long_option_color_never() {
        let args = vec!["--color=never".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Never);
    }

    #[test]
    fn test_parse_long_option_color_invalid() {
        let args = vec!["--color=invalid".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid color mode"));
    }

    #[test]
    fn test_parse_long_option_no_color() {
        let args = vec!["--no-color".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.color_mode, ColorMode::Never);
    }

    #[test]
    fn test_parse_long_option_differences_default() {
        let args = vec!["--differences".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_parse_long_option_differences_permanent() {
        let args = vec!["--differences=permanent".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_parse_long_option_differences_cumulative() {
        let args = vec!["--differences=cumulative".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_parse_long_option_differences_invalid() {
        let args = vec!["--differences=invalid".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid differences mode"));
    }

    #[test]
    fn test_parse_long_option_errexit() {
        let args = vec!["--errexit".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnError);
    }

    #[test]
    fn test_parse_long_option_chgexit() {
        let args = vec!["--chgexit".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnChange);
    }

    #[test]
    fn test_parse_long_option_equexit() {
        let args = vec!["--equexit=5".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
    }

    #[test]
    fn test_parse_long_option_equexit_missing_value() {
        let args = vec!["--equexit".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("requires an argument"));
    }

    #[test]
    fn test_parse_long_option_equexit_invalid_value() {
        let args = vec!["--equexit=abc".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid equexit"));
    }

    #[test]
    fn test_parse_long_option_equexit_zero() {
        let args = vec!["--equexit=0".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("positive"));
    }

    #[test]
    fn test_parse_long_option_beep() {
        let args = vec!["--beep".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(config.beep_on_error);
    }

    #[test]
    fn test_parse_long_option_no_rerun() {
        let args = vec!["--no-rerun".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        assert!(parser.parse_long_option(&mut config).is_ok());
        assert!(!config.rerun_on_resize);
    }

    #[test]
    fn test_parse_long_option_help() {
        let args = vec!["--help".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "help");
    }

    #[test]
    fn test_parse_long_option_version() {
        let args = vec!["--version".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "version");
    }

    #[test]
    fn test_parse_long_option_unknown() {
        let args = vec!["--unknown".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown option"));
    }

    #[test]
    fn test_parse_long_option_invalid_format() {
        let args = vec!["-short".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid long option"));
    }

    #[test]
    fn test_parse_long_option_with_unexpected_argument() {
        let args = vec!["--precise=value".to_string()];
        let mut parser = ArgParser::new(args);
        let mut config = Config::new();

        let result = parser.parse_long_option(&mut config);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("does not take an argument"));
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

    // extract_command 测试
    #[test]
    fn test_extract_command_simple() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["date".to_string()]);
    }

    #[test]
    fn test_extract_command_with_arguments() {
        let args = vec![
            "watch".to_string(),
            "echo".to_string(),
            "hello".to_string(),
            "world".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(
            command,
            vec!["echo".to_string(), "hello".to_string(), "world".to_string()]
        );
    }

    #[test]
    fn test_extract_command_with_separator() {
        let args = vec![
            "watch".to_string(),
            "-n".to_string(),
            "1".to_string(),
            "--".to_string(),
            "echo".to_string(),
            "hello".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"
        parser.next_arg(); // skip "-n"
        parser.next_arg(); // skip "1"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["echo".to_string(), "hello".to_string()]);
    }

    #[test]
    fn test_extract_command_with_separator_and_options_after() {
        // -- 之后的选项应该被当作命令参数
        let args = vec![
            "watch".to_string(),
            "--".to_string(),
            "ls".to_string(),
            "-la".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["ls".to_string(), "-la".to_string()]);
    }

    #[test]
    fn test_extract_command_empty() {
        let args = vec!["watch".to_string()];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let result = parser.extract_command();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No command specified"));
    }

    #[test]
    fn test_extract_command_only_separator() {
        let args = vec!["watch".to_string(), "--".to_string()];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let result = parser.extract_command();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No command specified"));
    }

    #[test]
    fn test_extract_command_with_dash_argument() {
        // 单独的 - 应该被当作命令参数（stdin）
        let args = vec!["watch".to_string(), "cat".to_string(), "-".to_string()];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["cat".to_string(), "-".to_string()]);
    }

    #[test]
    fn test_extract_command_complex_with_quotes() {
        // 测试包含特殊字符的命令
        let args = vec![
            "watch".to_string(),
            "echo".to_string(),
            "hello world".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["echo".to_string(), "hello world".to_string()]);
    }

    #[test]
    fn test_extract_command_after_all_options() {
        let args = vec![
            "watch".to_string(),
            "-n".to_string(),
            "1".to_string(),
            "-t".to_string(),
            "date".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"
        parser.next_arg(); // skip "-n"
        parser.next_arg(); // skip "1"
        parser.next_arg(); // skip "-t"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["date".to_string()]);
    }

    #[test]
    fn test_extract_command_unexpected_option() {
        // 如果在提取命令时遇到未处理的选项，应该报错
        let args = vec!["watch".to_string(), "-z".to_string()];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let result = parser.extract_command();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unexpected option"));
    }

    #[test]
    fn test_extract_command_multiple_separators() {
        // 第一个 -- 之后的所有内容都是命令，包括后续的 --
        let args = vec![
            "watch".to_string(),
            "--".to_string(),
            "echo".to_string(),
            "--".to_string(),
            "test".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(
            command,
            vec!["echo".to_string(), "--".to_string(), "test".to_string()]
        );
    }

    #[test]
    fn test_extract_command_with_long_options_in_command() {
        // -- 之后的长选项应该被当作命令参数
        let args = vec![
            "watch".to_string(),
            "--".to_string(),
            "ls".to_string(),
            "--color=auto".to_string(),
        ];
        let mut parser = ArgParser::new(args);
        parser.next_arg(); // skip "watch"

        let command = parser.extract_command().unwrap();
        assert_eq!(command, vec!["ls".to_string(), "--color=auto".to_string()]);
    }
}

// parse 方法测试
#[test]
fn test_parse_simple_command() {
    let args = vec!["watch".to_string(), "date".to_string()];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.command, vec!["date".to_string()]);
    assert_eq!(config.interval, 2.0); // 默认值
}

#[test]
fn test_parse_with_interval() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 1.0);
    assert_eq!(config.command, vec!["date".to_string()]);
}

#[test]
fn test_parse_with_multiple_options() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "-t".to_string(),
        "-p".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 1.0);
    assert!(!config.show_title);
    assert!(config.precise);
    assert_eq!(config.command, vec!["date".to_string()]);
}

#[test]
fn test_parse_with_long_options() {
    let args = vec![
        "watch".to_string(),
        "--interval=1.5".to_string(),
        "--no-title".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 1.5);
    assert!(!config.show_title);
    assert_eq!(config.command, vec!["date".to_string()]);
}

#[test]
fn test_parse_mixed_options() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "--no-title".to_string(),
        "-p".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 1.0);
    assert!(!config.show_title);
    assert!(config.precise);
    assert_eq!(config.command, vec!["date".to_string()]);
}

#[test]
fn test_parse_with_separator() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "--".to_string(),
        "ls".to_string(),
        "-la".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 1.0);
    assert_eq!(config.command, vec!["ls".to_string(), "-la".to_string()]);
}

#[test]
fn test_parse_command_with_arguments() {
    let args = vec![
        "watch".to_string(),
        "echo".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(
        config.command,
        vec!["echo".to_string(), "hello".to_string(), "world".to_string()]
    );
}

#[test]
fn test_parse_no_command() {
    let args = vec!["watch".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("No command specified"));
}

#[test]
fn test_parse_only_options() {
    let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("No command specified"));
}

#[test]
fn test_parse_help_short() {
    let args = vec!["watch".to_string(), "-h".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "help");
}

#[test]
fn test_parse_help_long() {
    let args = vec!["watch".to_string(), "--help".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "help");
}

#[test]
fn test_parse_version_short() {
    let args = vec!["watch".to_string(), "-v".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "version");
}

#[test]
fn test_parse_version_long() {
    let args = vec!["watch".to_string(), "--version".to_string()];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "version");
}

#[test]
fn test_parse_invalid_interval() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "0".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let result = parser.parse();
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("positive"));
}

#[test]
fn test_parse_all_exit_conditions() {
    // 测试 -e (errexit)
    let args = vec!["watch".to_string(), "-e".to_string(), "date".to_string()];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnError);

    // 测试 -g (chgexit)
    let args = vec!["watch".to_string(), "-g".to_string(), "date".to_string()];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnChange);

    // 测试 -q (equexit)
    let args = vec![
        "watch".to_string(),
        "-q".to_string(),
        "5".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
}

#[test]
fn test_parse_color_modes() {
    // 测试 -c
    let args = vec!["watch".to_string(), "-c".to_string(), "date".to_string()];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.color_mode, ColorMode::Always);

    // 测试 --color=auto
    let args = vec![
        "watch".to_string(),
        "--color=auto".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.color_mode, ColorMode::Auto);

    // 测试 --no-color
    let args = vec![
        "watch".to_string(),
        "--no-color".to_string(),
        "date".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    let config = parser.parse().unwrap();
    assert_eq!(config.color_mode, ColorMode::Never);
}

#[test]
fn test_parse_diff_mode() {
    let args = vec!["watch".to_string(), "-d".to_string(), "date".to_string()];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
}

#[test]
fn test_parse_complex_scenario() {
    let args = vec![
        "watch".to_string(),
        "-n".to_string(),
        "0.5".to_string(),
        "-p".to_string(),
        "-t".to_string(),
        "-d".to_string(),
        "-c".to_string(),
        "-e".to_string(),
        "--".to_string(),
        "ls".to_string(),
        "-la".to_string(),
        "/tmp".to_string(),
    ];
    let mut parser = ArgParser::new(args);

    let config = parser.parse().unwrap();
    assert_eq!(config.interval, 0.5);
    assert!(config.precise);
    assert!(!config.show_title);
    assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    assert_eq!(config.color_mode, ColorMode::Always);
    assert_eq!(config.exit_condition, ExitCondition::OnError);
    assert_eq!(
        config.command,
        vec!["ls".to_string(), "-la".to_string(), "/tmp".to_string()]
    );
}

#[test]
fn test_parse_option_order_independence() {
    // 选项顺序不应该影响结果
    let args1 = vec![
        "watch".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "-t".to_string(),
        "date".to_string(),
    ];
    let mut parser1 = ArgParser::new(args1);
    let config1 = parser1.parse().unwrap();

    let args2 = vec![
        "watch".to_string(),
        "-t".to_string(),
        "-n".to_string(),
        "1".to_string(),
        "date".to_string(),
    ];
    let mut parser2 = ArgParser::new(args2);
    let config2 = parser2.parse().unwrap();

    assert_eq!(config1.interval, config2.interval);
    assert_eq!(config1.show_title, config2.show_title);
    assert_eq!(config1.command, config2.command);
}

// print_help 和 print_version 测试
#[test]
fn test_print_help_output() {
    // 这个测试主要验证函数可以正常调用
    // 实际输出格式需要手动验证
    print_help();
    // 如果没有 panic，说明函数正常工作
}

#[test]
fn test_print_version_output() {
    // 这个测试主要验证函数可以正常调用
    // 实际输出格式需要手动验证
    print_version();
    // 如果没有 panic，说明函数正常工作
}

#[test]
fn test_help_option_triggers_help() {
    // 验证 -h 选项会触发帮助
    let args = vec!["watch".to_string(), "-h".to_string()];
    let mut parser = ArgParser::new(args);
    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "help");
}

#[test]
fn test_version_option_triggers_version() {
    // 验证 -v 选项会触发版本信息
    let args = vec!["watch".to_string(), "-v".to_string()];
    let mut parser = ArgParser::new(args);
    let result = parser.parse();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "version");
}


// 新的 clap-based 函数测试
#[test]
fn test_build_cli_creates_command() {
    let cli = build_cli();
    assert_eq!(cli.get_name(), "watch");
}

#[test]
fn test_parse_args_simple() {
    let args = vec!["watch", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.command, vec!["date".to_string()]);
    assert_eq!(config.interval, 2.0);
}

#[test]
fn test_parse_args_with_interval() {
    let args = vec!["watch", "-n", "1.5", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.interval, 1.5);
    assert_eq!(config.command, vec!["date".to_string()]);
}

#[test]
fn test_parse_args_with_precise() {
    let args = vec!["watch", "-p", "date"];
    let config = parse_args(args).unwrap();
    assert!(config.precise);
}

#[test]
fn test_parse_args_with_no_title() {
    let args = vec!["watch", "-t", "date"];
    let config = parse_args(args).unwrap();
    assert!(!config.show_title);
}

#[test]
fn test_parse_args_with_no_wrap() {
    let args = vec!["watch", "-w", "date"];
    let config = parse_args(args).unwrap();
    assert!(!config.wrap);
}

#[test]
fn test_parse_args_with_exec() {
    let args = vec!["watch", "-x", "date"];
    let config = parse_args(args).unwrap();
    assert!(config.use_exec);
}

#[test]
fn test_parse_args_with_color() {
    let args = vec!["watch", "-c", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.color_mode, ColorMode::Always);
}

#[test]
fn test_parse_args_with_no_color() {
    let args = vec!["watch", "-C", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.color_mode, ColorMode::Never);
}

#[test]
fn test_parse_args_with_differences() {
    let args = vec!["watch", "-d", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
}

#[test]
fn test_parse_args_with_errexit() {
    let args = vec!["watch", "-e", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnError);
}

#[test]
fn test_parse_args_with_chgexit() {
    let args = vec!["watch", "-g", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnChange);
}

#[test]
fn test_parse_args_with_equexit() {
    let args = vec!["watch", "-q", "5", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
}

#[test]
fn test_parse_args_with_beep() {
    let args = vec!["watch", "-b", "date"];
    let config = parse_args(args).unwrap();
    assert!(config.beep_on_error);
}

#[test]
fn test_parse_args_with_no_rerun() {
    let args = vec!["watch", "-r", "date"];
    let config = parse_args(args).unwrap();
    assert!(!config.rerun_on_resize);
}

#[test]
fn test_parse_args_help() {
    let args = vec!["watch", "-h"];
    let result = parse_args(args);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "help");
}

#[test]
fn test_parse_args_version() {
    let args = vec!["watch", "-v"];
    let result = parse_args(args);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "version");
}

#[test]
fn test_parse_args_long_options() {
    let args = vec!["watch", "--interval", "1.5", "--no-title", "--precise", "date"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.interval, 1.5);
    assert!(!config.show_title);
    assert!(config.precise);
}

#[test]
fn test_parse_args_multiple_command_args() {
    let args = vec!["watch", "echo", "hello", "world"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.command, vec!["echo".to_string(), "hello".to_string(), "world".to_string()]);
}

#[test]
fn test_parse_args_no_command() {
    let args = vec!["watch"];
    let result = parse_args(args);
    assert!(result.is_err());
}

#[test]
fn test_parse_args_invalid_interval() {
    let args = vec!["watch", "-n", "0", "date"];
    let result = parse_args(args);
    assert!(result.is_err());
}

#[test]
fn test_parse_args_complex() {
    let args = vec!["watch", "-n", "0.5", "-p", "-t", "-d", "-c", "-e", "ls", "-la"];
    let config = parse_args(args).unwrap();
    assert_eq!(config.interval, 0.5);
    assert!(config.precise);
    assert!(!config.show_title);
    assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    assert_eq!(config.color_mode, ColorMode::Always);
    assert_eq!(config.exit_condition, ExitCondition::OnError);
    assert_eq!(config.command, vec!["ls".to_string(), "-la".to_string()]);
}
