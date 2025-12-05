//! 命令行参数解析
//!
//! 本模块负责解析命令行参数并构建配置对象。
//! 支持 pmap 命令的所有选项：
//! - 显示格式（-x, -X, -XX, -d）
//! - 地址范围过滤（-A, --range）
//! - RC 文件操作（-c, -C, -n, -N）
//! - 其他选项（-q, -p）
//! - 帮助和版本（-h, --help, -V, --version）

use crate::config::ConfigBuilder;
use crate::types::{AddressRange, Config, DisplayFormat, RcOption};

/// 打印帮助信息
///
/// 输出 pmap 命令的使用说明、选项列表。
/// 格式与 procps-ng pmap 命令保持一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" pmap [options] PID [PID ...]");
    println!();
    println!("Options:");
    println!(" -x, --extended              show details");
    println!(" -X                          show even more details");
    println!("            WARNING: format changes according to /proc/PID/smaps");
    println!(" -XX                         show everything the kernel provides");
    println!(" -c, --read-rc               read the default rc");
    println!(" -C, --read-rc-from=<file>   read the rc from file");
    println!(" -n, --create-rc             create new default rc");
    println!(" -N, --create-rc-to=<file>   create new rc to file");
    println!("            NOTE: pid arguments are not allowed with -n, -N");
    println!(" -d, --device                show the device format");
    println!(" -q, --quiet                 do not display header and footer");
    println!(" -p, --show-path             show path in the mapping");
    println!(" -A, --range=<low>[,<high>]  limit results to the given range");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see pmap(1).");
}

/// 打印版本信息
///
/// 输出 pmap 命令的版本号，使用 Cargo 标准格式。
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
/// use pmap::cli::ArgParser;
///
/// let args = vec!["pmap".to_string(), "1234".to_string()];
/// let mut parser = ArgParser::new(args);
/// let config = parser.parse().unwrap();
/// assert_eq!(config.pids, vec![1234]);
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
    pub fn new(args: Vec<String>) -> Self {
        Self { args, current: 0 }
    }

    /// 查看当前参数但不移动位置
    fn peek(&self) -> Option<&String> {
        self.args.get(self.current)
    }

    /// 获取下一个参数的引用并移动位置
    fn next_arg(&mut self) -> Option<&String> {
        let arg = self.args.get(self.current);
        if arg.is_some() {
            self.current += 1;
        }
        arg
    }

    /// 检查是否还有更多参数
    fn has_more(&self) -> bool {
        self.current < self.args.len()
    }

    /// 解析地址范围
    ///
    /// # 参数
    ///
    /// - `value`: 地址范围字符串，格式为 "low" 或 "low,high"
    ///
    /// # 返回值
    ///
    /// - `Ok(AddressRange)`: 解析成功的地址范围
    /// - `Err(String)`: 解析失败，包含错误信息
    fn parse_range(value: &str) -> Result<AddressRange, String> {
        let parts: Vec<&str> = value.split(',').collect();
        
        if parts.is_empty() || parts.len() > 2 {
            return Err("Invalid range format. Expected: <low>[,<high>]".to_string());
        }
        
        // 解析起始地址
        let low_str = parts[0].trim();
        let low = if low_str.starts_with("0x") || low_str.starts_with("0X") {
            u64::from_str_radix(&low_str[2..], 16)
        } else {
            low_str.parse::<u64>()
        }
        .map_err(|_| format!("Invalid low address: {}", low_str))?;
        
        // 解析结束地址（如果有）
        let high = if parts.len() == 2 {
            let high_str = parts[1].trim();
            let h = if high_str.starts_with("0x") || high_str.starts_with("0X") {
                u64::from_str_radix(&high_str[2..], 16)
            } else {
                high_str.parse::<u64>()
            }
            .map_err(|_| format!("Invalid high address: {}", high_str))?;
            Some(h)
        } else {
            None
        };
        
        Ok(AddressRange::new(low, high))
    }

    /// 解析 RC 文件选项
    ///
    /// # 参数
    ///
    /// - `arg`: 选项字符串
    /// - `value`: 可选的文件路径
    ///
    /// # 返回值
    ///
    /// - `Ok(RcOption)`: 解析成功的 RC 选项
    /// - `Err(String)`: 解析失败，包含错误信息
    fn parse_rc_option(arg: &str, value: Option<String>) -> Result<RcOption, String> {
        match arg {
            "-c" | "--read-rc" => {
                if value.is_some() {
                    return Err(format!("Option {} does not take an argument", arg));
                }
                Ok(RcOption::Read)
            }
            "-C" | "--read-rc-from" => {
                let path = value.ok_or_else(|| format!("Option {} requires an argument", arg))?;
                Ok(RcOption::ReadFrom(path))
            }
            "-n" | "--create-rc" => {
                if value.is_some() {
                    return Err(format!("Option {} does not take an argument", arg));
                }
                Ok(RcOption::Create)
            }
            "-N" | "--create-rc-to" => {
                let path = value.ok_or_else(|| format!("Option {} requires an argument", arg))?;
                Ok(RcOption::CreateTo(path))
            }
            _ => Err(format!("Invalid RC option: {}", arg)),
        }
    }

    /// 解析 PID 列表
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<i32>)`: 解析成功的 PID 列表
    /// - `Err(String)`: 解析失败，包含错误信息
    fn parse_pids(&mut self) -> Result<Vec<i32>, String> {
        let mut pids = Vec::new();
        
        while self.has_more() {
            let arg = self.next_arg().unwrap();
            
            // 如果遇到选项，说明 PID 列表结束
            if arg.starts_with('-') {
                return Err(format!("Unexpected option '{}' after PIDs", arg));
            }
            
            // 解析 PID
            let pid = arg
                .parse::<i32>()
                .map_err(|_| format!("Invalid PID: {}", arg))?;
            
            if pid <= 0 {
                return Err(format!("PID must be positive: {}", pid));
            }
            
            pids.push(pid);
        }
        
        Ok(pids)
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

        // 处理特殊的 -XX 选项
        if arg == "-XX" {
            builder = builder.format(DisplayFormat::Everything);
            return Ok(builder);
        }

        // 处理单个短选项
        let option_char = arg.chars().nth(1).unwrap();

        match option_char {
            'x' => {
                builder = builder.format(DisplayFormat::Extended);
                Ok(builder)
            }
            'X' => {
                builder = builder.format(DisplayFormat::Detailed);
                Ok(builder)
            }
            'd' => {
                builder = builder.format(DisplayFormat::Device);
                Ok(builder)
            }
            'q' => {
                builder = builder.quiet(true);
                Ok(builder)
            }
            'p' => {
                builder = builder.show_path(true);
                Ok(builder)
            }
            'A' => {
                // -A <range>: 设置地址范围
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -A requires an argument".to_string())?;
                let range = Self::parse_range(value)?;
                builder = builder.range(range.low, range.high);
                Ok(builder)
            }
            'c' => {
                let rc_option = Self::parse_rc_option("-c", None)?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            'C' => {
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -C requires an argument".to_string())?;
                let rc_option = Self::parse_rc_option("-C", Some(value.clone()))?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            'n' => {
                let rc_option = Self::parse_rc_option("-n", None)?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            'N' => {
                let value = self
                    .next_arg()
                    .ok_or_else(|| "Option -N requires an argument".to_string())?;
                let rc_option = Self::parse_rc_option("-N", Some(value.clone()))?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            'h' => Err("help".to_string()),
            'V' => Err("version".to_string()),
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
    fn parse_long_option(&mut self, mut builder: ConfigBuilder) -> Result<ConfigBuilder, String> {
        let arg = self
            .next_arg()
            .ok_or_else(|| "Expected option".to_string())?;

        if !arg.starts_with("--") || arg.len() < 3 {
            return Err(format!(
                "Invalid long option '{}': long options must start with '--' and have at least one character",
                arg
            ));
        }

        // 分离选项名和值（处理 --option=value 格式）
        let (option_name, option_value) = if let Some(eq_pos) = arg.find('=') {
            (&arg[2..eq_pos], Some(&arg[eq_pos + 1..]))
        } else {
            (&arg[2..], None)
        };

        match option_name {
            "extended" => {
                if option_value.is_some() {
                    return Err("Option --extended does not take an argument".to_string());
                }
                builder = builder.format(DisplayFormat::Extended);
                Ok(builder)
            }
            "device" => {
                if option_value.is_some() {
                    return Err("Option --device does not take an argument".to_string());
                }
                builder = builder.format(DisplayFormat::Device);
                Ok(builder)
            }
            "quiet" => {
                if option_value.is_some() {
                    return Err("Option --quiet does not take an argument".to_string());
                }
                builder = builder.quiet(true);
                Ok(builder)
            }
            "show-path" => {
                if option_value.is_some() {
                    return Err("Option --show-path does not take an argument".to_string());
                }
                builder = builder.show_path(true);
                Ok(builder)
            }
            "range" => {
                let value = option_value
                    .ok_or_else(|| "Option --range requires an argument".to_string())?;
                let range = Self::parse_range(value)?;
                builder = builder.range(range.low, range.high);
                Ok(builder)
            }
            "read-rc" => {
                if option_value.is_some() {
                    return Err("Option --read-rc does not take an argument".to_string());
                }
                let rc_option = Self::parse_rc_option("--read-rc", None)?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            "read-rc-from" => {
                let value = option_value
                    .ok_or_else(|| "Option --read-rc-from requires an argument".to_string())?;
                let rc_option = Self::parse_rc_option("--read-rc-from", Some(value.to_string()))?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            "create-rc" => {
                if option_value.is_some() {
                    return Err("Option --create-rc does not take an argument".to_string());
                }
                let rc_option = Self::parse_rc_option("--create-rc", None)?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            "create-rc-to" => {
                let value = option_value
                    .ok_or_else(|| "Option --create-rc-to requires an argument".to_string())?;
                let rc_option = Self::parse_rc_option("--create-rc-to", Some(value.to_string()))?;
                builder = builder.rc_option(rc_option);
                Ok(builder)
            }
            "help" => {
                if option_value.is_some() {
                    return Err("Option --help does not take an argument".to_string());
                }
                Err("help".to_string())
            }
            "version" => {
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
    /// 3. 循环处理所有选项
    /// 4. 提取 PID 列表
    /// 5. 验证配置有效性
    /// 6. 返回最终配置
    pub fn parse(&mut self) -> Result<Config, String> {
        // 创建配置构建器
        let mut builder = ConfigBuilder::new();

        // 跳过程序名（第一个参数）
        if self.has_more() {
            self.next_arg();
        }

        // 循环处理所有选项
        while self.has_more() {
            let arg = self
                .peek()
                .ok_or_else(|| "Unexpected end of arguments".to_string())?;

            // 如果不是选项，说明是 PID 列表开始
            if !arg.starts_with('-') {
                break;
            }

            // 检查是否是长选项
            if arg.starts_with("--") {
                match self.parse_long_option(builder) {
                    Ok(b) => {
                        builder = b;
                        continue;
                    }
                    Err(e) if e == "help" || e == "version" => {
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                }
            }

            // 检查是否是短选项
            if arg.starts_with('-') {
                match self.parse_short_option(builder) {
                    Ok(b) => {
                        builder = b;
                        continue;
                    }
                    Err(e) if e == "help" || e == "version" => {
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                }
            }
        }

        // 提取 PID 列表
        let pids = self.parse_pids()?;
        builder = builder.pids(pids);

        // 构建并验证配置
        builder.build().map_err(|e| e.to_string())
    }
}