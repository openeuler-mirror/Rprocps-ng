//! 命令行参数解析模块
//!
//! 本模块负责解析 kill 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-s, --signal <SIGNAL>`: 指定要发送的信号
//! - `-l, --list [SIGNAL]`: 列出信号名称，可选查询特定信号
//! - `-L, --table`: 以表格格式列出信号
//! - `-v, --verbose`: 详细输出模式
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 信号格式
//!
//! 支持多种信号指定格式：
//! - 数字: `9`, `15`, `34`
//! - 名称: `SIGTERM`, `TERM`, `SIGKILL`, `KILL`
//! - 实时信号: `SIGRTMIN`, `SIGRTMIN+5`, `SIGRTMAX-10`
//! - 短格式: `-9`, `-TERM`, `-KILL`
//!
//! # 目标格式
//!
//! - 正数: 进程 PID
//! - 负数: 进程组 PGID
//! - `-1`: 所有进程（需要权限）
//!
//! # 示例
//!
//! ```rust,no_run
//! use kill::cli;
//!
//! // 解析命令行参数
//! let config = cli::parse().expect("Failed to parse arguments");
//! ```

use crate::lookup;
use crate::signal::SignalParser;
use crate::types::{Config, ListFormat, Target};

/// 命令行参数解析器
///
/// 负责解析和验证 kill 命令的命令行参数。
/// 使用迭代器模式逐个处理参数。
///
/// # 字段
///
/// - `args`: 参数迭代器
/// - `pos`: 当前参数位置（用于错误报告）
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli::ArgParser;
///
/// let args = vec!["kill".to_string(), "-9".to_string(), "1234".to_string()];
/// let mut parser = ArgParser::new(args.into_iter().skip(1));
/// // 解析参数...
/// ```
#[derive(Debug)]
pub struct ArgParser<I: Iterator<Item = String>> {
    /// 参数迭代器
    args: I,
    /// 当前参数位置（用于错误报告）
    pos: usize,
}

impl<I: Iterator<Item = String>> ArgParser<I> {
    /// 创建新的参数解析器
    ///
    /// # 参数
    ///
    /// - `args`: 参数迭代器（通常是 `std::env::args().skip(1)`）
    ///
    /// # 返回值
    ///
    /// 返回新的 `ArgParser` 实例
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use kill::cli::ArgParser;
    ///
    /// let args = std::env::args().skip(1);
    /// let parser = ArgParser::new(args);
    /// ```
    pub fn new(args: I) -> Self {
        Self { args, pos: 0 }
    }

    /// 获取下一个参数
    ///
    /// # 返回值
    ///
    /// - `Some(String)`: 下一个参数
    /// - `None`: 没有更多参数
    fn next_arg(&mut self) -> Option<String> {
        self.pos += 1;
        self.args.next()
    }

    /// 查看下一个参数但不消费
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 下一个参数的引用
    /// - `None`: 没有更多参数
    ///
    /// 注意：此方法需要 `Peekable` 迭代器，当前实现暂不支持
    #[allow(dead_code)]
    fn peek_arg(&self) -> Option<&String> {
        // TODO: 需要将 args 改为 Peekable<I> 才能实现
        None
    }

    /// 解析所有参数并返回配置
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 成功解析的配置
    /// - `Err(String)`: 解析错误消息
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use kill::cli::ArgParser;
    ///
    /// let args = std::env::args().skip(1);
    /// let mut parser = ArgParser::new(args);
    /// match parser.parse() {
    ///     Ok(config) => println!("Parsed config: {:?}", config),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn parse(&mut self) -> Result<Config, String> {
        let mut config = Config::default();
        let mut options_ended = false;  // 标记是否遇到了 -- 分隔符
        let mut signal_specified = false;  // 标记是否已经指定了信号

        // 遍历所有参数
        while let Some(arg) = self.next_arg() {
            // 检查是否是 -- 分隔符
            if arg == "--" && !options_ended {
                options_ended = true;
                continue;
            }

            // 处理选项（如果还没遇到 -- 分隔符）
            if !options_ended {
                if let Some(opts) = arg.strip_prefix('-') {
                    // 处理长选项
                    if let Some(long_opt) = opts.strip_prefix('-') {
                    // 检查是否包含等号（原生 kill 不支持等号语法）
                    if long_opt.contains('=') {
                        // 将整个参数作为信号名处理（去掉第一个 '-'）
                        let signal_spec = format!("-{}", long_opt);
                        let parser = SignalParser::new();
                        match parser.parse(&signal_spec) {
                            Ok(signal) => {
                                config.signal = signal;
                                signal_specified = true;
                            }
                            Err(_) => {
                                return Err(format!("invalid signal name or number: {}", signal_spec));
                            }
                        }
                        continue;
                    }
                    
                    match long_opt {
                        "help" => {
                            print_help();
                            std::process::exit(0);
                        }
                        "version" => {
                            print_version();
                            std::process::exit(0);
                        }
                        "list" => {
                            // -l/--list 选项：列出信号或查询特定信号
                            config.list_signals = true;

                            // 检查是否有下一个参数（可选的信号规范）
                            if let Some(next_arg) = self.next_arg() {
                                // 如果下一个参数不是选项，则作为信号规范
                                if !next_arg.starts_with('-') {
                                    // 解析信号规范
                                    let parser = SignalParser::new();
                                    match parser.parse(&next_arg) {
                                        Ok(signal) => {
                                            config.query_signal = Some(signal);
                                            config.list_format = Some(ListFormat::Query);
                                        }
                                        Err(_) => {
                                            // 查询模式下，只输出简单错误消息（不包含信号列表）
                                            return Err(format!("unknown signal: {next_arg}"));
                                        }
                                    }
                                } else {
                                    // 下一个参数是选项，需要放回去
                                    // 但由于我们已经消费了它，这里设置为单行格式
                                    // 实际上这是一个设计问题，我们需要 peek 功能
                                    // 暂时先设置为单行格式，并将这个参数作为错误处理
                                    return Err(format!(
                                        "unexpected option after --list: {next_arg}"
                                    ));
                                }
                            } else {
                                // 没有参数，使用单行格式
                                config.list_format = Some(ListFormat::OneLine);
                            }
                        }
                        "table" => {
                            // -L/--table 选项：以表格格式列出信号
                            config.list_signals = true;
                            config.list_format = Some(ListFormat::Table);
                        }
                        "signal" => {
                            // -s/--signal 选项：指定要发送的信号
                            // 需要下一个参数作为信号规范
                            if let Some(signal_spec) = self.next_arg() {
                                // 解析信号规范
                                let parser = SignalParser::new();
                                match parser.parse(&signal_spec) {
                                    Ok(signal) => {
                                        config.signal = signal;
                                    }
                                    Err(_) => {
                                        let valid_signals = parser.get_valid_signals_list();
                                        return Err(format!("unknown signal {signal_spec}; valid signals:\n{valid_signals}"));
                                    }
                                }
                            } else {
                                return Err("option '--signal' requires an argument".to_string());
                            }
                        }
                        "verbose" => {
                            // -v/--verbose 选项：启用详细输出模式
                            // 注意：在原生 kill 中，-v 与 -q 组合时会输出版本信息
                            config.verbose = true;
                        }
                        "pid" => {
                            // -p/--pid 选项：仅打印 PID 而不发送信号
                            config.print_pids = true;
                        }
                        "require-handler" => {
                            // -r/--require-handler 选项：要求信号处理器存在
                            config.require_handler = true;
                        }
                        "all" => {
                            // -a/--all 选项：不限制按名称查找进程时的 UID
                            config.all = true;
                        }
                        "queue" => {
                            // -q/--queue 选项：使用 sigqueue(2) 发送信号并传递值
                            // 需要下一个参数作为要传递的值
                            if let Some(value_str) = self.next_arg() {
                                match value_str.parse::<i32>() {
                                    Ok(value) => {
                                        config.queue_value = Some(value);
                                    }
                                    Err(_) => {
                                        // 匹配原生 kill 的错误消息格式
                                        if value_str.parse::<i64>().is_ok() {
                                            return Err(format!("argument error: '{}': Numerical result out of range", value_str));
                                        } else {
                                            return Err(format!("argument error: '{}'", value_str));
                                        }
                                    }
                                }
                            } else {
                                return Err("option '--queue' requires an argument".to_string());
                            }
                        }
                        "timeout" => {
                            // --timeout 选项：等待超时后发送后续信号
                            // 格式：--timeout <milliseconds> <follow-up signal>
                            // 需要两个参数：超时时间（毫秒）和后续信号
                            if let Some(timeout_str) = self.next_arg() {
                                match timeout_str.parse::<u64>() {
                                    Ok(timeout_ms) => {
                                        // 获取后续信号
                                        if let Some(signal_spec) = self.next_arg() {
                                            let parser = SignalParser::new();
                                            match parser.parse(&signal_spec) {
                                                Ok(signal) => {
                                                    config.timeout = Some((timeout_ms, signal));
                                                }
                                                Err(_) => {
                                                    // 匹配原生 kill 的错误消息格式（包含有效信号列表）
                                                    let valid_signals = parser.get_valid_signals_list();
                                                    return Err(format!("unknown signal {}; valid signals:\n{}", signal_spec, valid_signals));
                                                }
                                            }
                                        } else {
                                            return Err("option '--timeout' requires two arguments: <milliseconds> <signal>".to_string());
                                        }
                                    }
                                    Err(_) => {
                                        // 匹配原生 kill 的错误消息格式
                                        return Err(format!("argument error: '{}'", timeout_str));
                                    }
                                }
                            } else {
                                return Err("option '--timeout' requires two arguments: <milliseconds> <signal>".to_string());
                            }
                        }
                        _ => {
                            // TODO: 其他长选项将在后续任务中实现
                            return Err(format!("unknown option: --{long_opt}"));
                        }
                    }
                } else {
                    // 处理短选项
                    // 短选项可能是单个字符或多个字符组合

                    // 遍历每个字符
                    #[allow(clippy::never_loop)]
                    for ch in opts.chars() {
                        match ch {
                            'h' => {
                                print_help();
                                std::process::exit(0);
                            }
                            'V' => {
                                print_version();
                                std::process::exit(0);
                            }
                            'l' => {
                                // -l 选项：列出信号或查询特定信号
                                config.list_signals = true;

                                // 检查是否有下一个参数（可选的信号规范）
                                if let Some(next_arg) = self.next_arg() {
                                    // 如果下一个参数不是选项，则作为信号规范
                                    if !next_arg.starts_with('-') {
                                        // 解析信号规范
                                        let parser = SignalParser::new();
                                        match parser.parse(&next_arg) {
                                            Ok(signal) => {
                                                config.query_signal = Some(signal);
                                                config.list_format = Some(ListFormat::Query);
                                            }
                                            Err(_) => {
                                                // 查询模式下，只输出简单错误消息（不包含信号列表）
                                                return Err(format!("unknown signal: {next_arg}"));
                                            }
                                        }
                                    } else {
                                        // 下一个参数是选项，需要放回去
                                        // 暂时返回错误
                                        return Err(format!(
                                            "unexpected option after -l: {next_arg}"
                                        ));
                                    }
                                } else {
                                    // 没有参数，使用单行格式
                                    config.list_format = Some(ListFormat::OneLine);
                                }

                                // -l 选项处理完毕，退出循环
                                break;
                            }
                            'L' => {
                                // -L 选项：以表格格式列出信号
                                config.list_signals = true;
                                config.list_format = Some(ListFormat::Table);

                                // -L 选项处理完毕，退出循环
                                break;
                            }
                            's' => {
                                // -s 选项：指定要发送的信号
                                // 需要下一个参数作为信号规范
                                if let Some(signal_spec) = self.next_arg() {
                                    // 解析信号规范
                                    let parser = SignalParser::new();
                                    match parser.parse(&signal_spec) {
                                        Ok(signal) => {
                                            config.signal = signal;
                                            signal_specified = true;  // 标记信号已指定
                                        }
                                        Err(_) => {
                                            let valid_signals = parser.get_valid_signals_list();
                                            return Err(format!("unknown signal {signal_spec}; valid signals:\n{valid_signals}"));
                                        }
                                    }
                                } else {
                                    return Err("option '-s' requires an argument".to_string());
                                }

                                // -s 选项处理完毕，退出循环
                                break;
                            }
                            'v' => {
                                // -v 选项：启用详细输出模式
                                config.verbose = true;
                                // 继续处理可能的其他短选项组合
                            }
                            'p' => {
                                // -p 选项：仅打印 PID 而不发送信号
                                config.print_pids = true;
                                // 继续处理可能的其他短选项组合
                            }
                            'r' => {
                                // -r 选项：要求信号处理器存在
                                config.require_handler = true;
                                // 继续处理可能的其他短选项组合
                            }
                            'a' => {
                                // -a 选项：不限制按名称查找进程时的 UID
                                config.all = true;
                                // 继续处理可能的其他短选项组合
                            }
                            'q' => {
                                // -q 选项：使用 sigqueue(2) 发送信号并传递值
                                // 需要下一个参数作为要传递的值
                                if let Some(value_str) = self.next_arg() {
                                    match value_str.parse::<i32>() {
                                        Ok(value) => {
                                            config.queue_value = Some(value);
                                        }
                                        Err(_) => {
                                            // 匹配原生 kill 的错误消息格式
                                            if value_str.parse::<i64>().is_ok() {
                                                return Err(format!("argument error: '{}': Numerical result out of range", value_str));
                                            } else {
                                                return Err(format!("argument error: '{}'", value_str));
                                            }
                                        }
                                    }
                                } else {
                                    return Err("option '-q' requires an argument".to_string());
                                }
                                
                                // -q 选项处理完毕，退出循环
                                break;
                            }
                            _ => {
                                // 可能是短格式信号（如 -9, -TERM, -SIGKILL）
                                // 或者是负数 PID（如 -1, -5678）

                                // 策略：
                                // 1. 如果已经指定了信号，则作为负数 PID
                                // 2. 如果是纯数字且在信号范围内（0-31），优先作为信号
                                // 3. 如果是纯数字但超出信号范围，作为 PID
                                // 4. 如果不是纯数字，尝试作为信号名称

                                if opts.chars().all(|c| c.is_ascii_digit()) {
                                    if let Ok(num) = opts.parse::<i32>() {
                                        // 如果已经指定了信号，则作为负数 PID
                                        if signal_specified {
                                            let pid = -num;
                                            match Target::parse(pid) {
                                                Ok(target) => {
                                                    config.targets.push(target);
                                                    break;
                                                }
                                                Err(e) => {
                                                    return Err(e);
                                                }
                                            }
                                        }
                                        
                                        // 0-31 范围内，优先作为信号（0 是 null signal，用于检查进程是否存在）
                                        if (0..=31).contains(&num) {
                                            let parser = SignalParser::new();
                                            if let Ok(signal) = parser.parse(opts) {
                                                config.signal = signal;
                                                signal_specified = true;  // 标记信号已指定
                                                break;
                                            }
                                        }
                                        // 超出信号范围或解析失败，作为负数 PID
                                        let pid = -num;
                                        match Target::parse(pid) {
                                            Ok(target) => {
                                                config.targets.push(target);
                                                break;
                                            }
                                            Err(e) => {
                                                return Err(e);
                                            }
                                        }
                                    }
                                }

                                // 不是纯数字，尝试作为信号名称解析
                                let parser = SignalParser::new();
                                match parser.parse(opts) {
                                    Ok(signal) => {
                                        config.signal = signal;
                                        signal_specified = true;  // 标记信号已指定
                                        break;
                                    }
                                    Err(_) => {
                                        // 尝试解析整个选项字符串作为信号
                                        return Err(format!("invalid signal name or number: {opts}"));
                                    }
                                }
                            }
                        }
                    }
                    }
                } else {
                    // 处理目标 PID 或进程名称参数
                    let targets = Self::parse_target_or_process_name(&arg, config.all)?;
                    config.targets.extend(targets);
                }
            } else {
                // 遇到 -- 后，所有参数都作为 PID 或进程名称处理
                let targets = Self::parse_target_or_process_name(&arg, config.all)?;
                config.targets.extend(targets);
            }
        }

        // 检查互斥选项
        if config.print_pids && config.queue_value.is_some() {
            return Err("--pid and --queue are mutually exclusive".to_string());
        }
        
        // 特殊处理：-v 与 -q 组合时，原生 kill 输出版本信息
        if config.verbose && config.queue_value.is_some() {
            print_version();
            std::process::exit(0);
        }
        
        // Task 3.9: 验证配置的有效性
        config.validate()?;

        Ok(config)
    }

    /// 解析目标参数（PID 或进程名称）
    ///
    /// # 参数
    ///
    /// - `arg`: 参数字符串（可能是 PID 或进程名称）
    /// - `all_users`: 是否查找所有用户的进程
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<Target>)`: 成功解析的目标列表
    /// - `Err(String)`: 解析错误消息
    fn parse_target_or_process_name(arg: &str, all_users: bool) -> Result<Vec<Target>, String> {
        // 首先尝试将参数解析为整数（PID）
        match arg.parse::<i32>() {
            Ok(pid) => {
                // 使用 Target::parse() 解析 PID
                Target::parse(pid).map(|target| vec![target])
            }
            Err(_) => {
                // 不是有效的整数，检查是否是进程名称
                if lookup::is_process_name(arg) {
                    // 这是一个进程名称，查找对应的 PID
                    match lookup::find_processes_by_name(arg, all_users) {
                        Ok(pids) => {
                            if pids.is_empty() {
                                // 没有找到匹配的进程
                                return Err(format!("cannot find process \"{arg}\""));
                            }
                            // 将找到的所有 PID 转换为 Target
                            pids.into_iter()
                                .map(Target::parse)
                                .collect::<Result<Vec<_>, _>>()
                        }
                        Err(_) => {
                            // 查找进程时出错
                            Err(format!("cannot find process \"{arg}\""))
                        }
                    }
                } else {
                    // 不是有效的整数也不是进程名称
                    Err(format!("cannot find process \"{arg}\""))
                }
            }
        }
    }
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(String)`: 解析错误消息
///
/// # 错误
///
/// 当遇到以下情况时返回错误：
/// - 无效的选项
/// - 缺少必需的参数
/// - 无效的信号格式
/// - 无效的 PID 格式
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// match cli::parse() {
///     Ok(config) => {
///         // 使用配置
///         println!("Signal: {:?}", config.signal);
///     }
///     Err(e) => {
///         eprintln!("Error: {}", e);
///         std::process::exit(1);
///     }
/// }
/// ```
pub fn parse() -> Result<Config, String> {
    let args = std::env::args().skip(1);
    let mut parser = ArgParser::new(args);
    parser.parse()
}

/// 打印帮助信息到标准输出
///
/// 显示 kill 命令的使用说明和所有可用选项。
/// 格式完全对齐 procps-ng 的输出。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_help();
/// ```
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" kill [options] <pid>|<name>...");
    println!();
    println!("Forcibly terminate a process.");
    println!();
    println!("Options:");
    println!(" -a, --all              do not restrict the name-to-pid conversion to processes");
    println!("                          with the same uid as the present process");
    println!(" -s, --signal <signal>  send this <signal> instead of SIGTERM");
    println!(" -q, --queue <value>    use sigqueue(2), not kill(2), and pass <value> as data");
    println!("     --timeout <milliseconds> <follow-up signal>");
    println!("                        wait up to timeout and send follow-up signal");
    println!(" -p, --pid              print pids without signaling them");
    println!(" -l, --list[=<signal>]  list signal names, or convert a signal number to a name");
    println!(" -L, --table            list signal names and numbers");
    println!(" -r, --require-handler  do not send signal if signal handler is not present");
    println!("     --verbose          print pids that will be signaled");
    println!();
    println!(" -h, --help             display this help");
    println!(" -V, --version          display version");
    println!();
    println!("For more details see kill(1).");
}

/// 打印版本信息到标准输出
///
/// 显示 kill 命令的版本信息。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::cli;
///
/// cli::print_version();
/// ```
pub fn print_version() {
    println!("kill {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_args() {
        // 测试空参数列表
        // 注意：实际测试需要模拟 std::env::args()
        // 这里只是占位测试
    }

    #[test]
    fn test_print_help_no_panic() {
        // 确保 print_help 不会 panic
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        // 确保 print_version 不会 panic
        print_version();
    }

    #[test]
    fn test_print_help_contains_usage() {
        // 验证帮助信息包含关键内容
        // 注意：这个测试只验证函数不会 panic
        // 实际输出验证需要捕获 stdout
        print_help();
    }

    #[test]
    fn test_print_version_format() {
        // 验证版本信息格式
        // 注意：这个测试只验证函数不会 panic
        // 实际输出验证需要捕获 stdout
        print_version();
    }

    // ArgParser 测试

    #[test]
    fn test_arg_parser_new() {
        // 测试创建 ArgParser
        let args = vec!["arg1".to_string(), "arg2".to_string()];
        let parser = ArgParser::new(args.into_iter());
        assert_eq!(parser.pos, 0);
    }

    #[test]
    fn test_arg_parser_next_arg() {
        // 测试获取下一个参数
        let args = vec!["arg1".to_string(), "arg2".to_string()];
        let mut parser = ArgParser::new(args.into_iter());

        assert_eq!(parser.next_arg(), Some("arg1".to_string()));
        assert_eq!(parser.pos, 1);

        assert_eq!(parser.next_arg(), Some("arg2".to_string()));
        assert_eq!(parser.pos, 2);

        assert_eq!(parser.next_arg(), None);
        assert_eq!(parser.pos, 3);
    }

    #[test]
    fn test_arg_parser_parse_empty() {
        // 测试解析空参数列表 - 应该返回错误（没有目标）
        let args: Vec<String> = vec![];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not enough arguments"));
    }

    #[test]
    fn test_arg_parser_parse_returns_config() {
        // 测试解析返回 Config
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    // Task 3.4: 基础选项解析测试

    #[test]
    fn test_parse_unknown_long_option() {
        // 测试未知长选项
        let args = vec!["--unknown".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown option"));
    }

    #[test]
    fn test_parse_unknown_short_option() {
        // 测试未知短选项
        // 注意：-x 会被解析为信号格式，所以错误消息是 "invalid signal name or number"
        let args = vec!["-x".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid signal name or number"));
    }

    #[test]
    fn test_parse_combined_unknown_options() {
        // 测试组合的未知短选项
        // 注意：-xyz 会被解析为信号格式，所以错误消息是 "invalid signal name or number"
        let args = vec!["-xyz".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid signal name or number"));
    }

    #[test]
    fn test_parse_non_option_argument() {
        // 测试非选项参数（PID）
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        // 目前应该成功，因为我们还没有实现 PID 解析
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_multiple_non_option_arguments() {
        // 测试多个非选项参数
        let args = vec!["1234".to_string(), "5678".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_mixed_options_and_arguments() {
        // 测试混合选项和参数
        // 注意：-h 和 -V 会导致程序退出，所以这里不测试它们
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    // Task 3.5: 信号列表选项测试

    #[test]
    fn test_parse_list_short_option() {
        let args = vec!["-l".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::OneLine));
        assert!(config.query_signal.is_none());
    }

    #[test]
    fn test_parse_list_long_option() {
        let args = vec!["--list".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::OneLine));
        assert!(config.query_signal.is_none());
    }

    #[test]
    fn test_parse_table_short_option() {
        let args = vec!["-L".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Table));
        assert!(config.query_signal.is_none());
    }

    #[test]
    fn test_parse_table_long_option() {
        let args = vec!["--table".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Table));
        assert!(config.query_signal.is_none());
    }

    #[test]
    fn test_parse_list_with_signal_number() {
        let args = vec!["-l".to_string(), "15".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    #[test]
    fn test_parse_list_with_signal_name() {
        let args = vec!["-l".to_string(), "SIGTERM".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    #[test]
    fn test_parse_list_with_signal_short_name() {
        let args = vec!["-l".to_string(), "TERM".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    #[test]
    fn test_parse_list_long_with_signal_number() {
        let args = vec!["--list".to_string(), "9".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    #[test]
    fn test_parse_list_with_invalid_signal() {
        let args = vec!["-l".to_string(), "INVALID".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "unknown signal: INVALID");
    }

    #[test]
    fn test_parse_list_with_invalid_signal_number() {
        let args = vec!["-l".to_string(), "999".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "unknown signal: 999");
    }

    #[test]
    fn test_parse_list_with_realtime_signal() {
        let args = vec!["-l".to_string(), "SIGRTMIN".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    #[test]
    fn test_parse_list_with_realtime_signal_offset() {
        let args = vec!["-l".to_string(), "SIGRTMIN+5".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.list_signals);
        assert_eq!(config.list_format, Some(ListFormat::Query));
        assert!(config.query_signal.is_some());
    }

    // Task 3.6: 信号指定选项测试

    #[test]
    fn test_parse_signal_short_option_with_number() {
        let args = vec!["-s".to_string(), "9".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
    }

    #[test]
    fn test_parse_signal_short_option_with_name() {
        let args = vec!["-s".to_string(), "SIGTERM".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_parse_signal_short_option_with_short_name() {
        let args = vec!["-s".to_string(), "TERM".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_parse_signal_long_option_with_number() {
        let args = vec!["--signal".to_string(), "15".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_parse_signal_long_option_with_name() {
        let args = vec![
            "--signal".to_string(),
            "SIGKILL".to_string(),
            "1234".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
    }

    #[test]
    fn test_parse_signal_short_format_number() {
        let args = vec!["-9".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
    }

    #[test]
    fn test_parse_signal_short_format_name() {
        let args = vec!["-TERM".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_parse_signal_short_format_full_name() {
        let args = vec!["-SIGKILL".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
    }

    #[test]
    fn test_parse_signal_short_format_realtime() {
        let args = vec!["-SIGRTMIN".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(0));
    }

    #[test]
    fn test_parse_signal_short_format_realtime_offset() {
        let args = vec!["-SIGRTMIN+5".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(5));
    }

    #[test]
    fn test_parse_signal_short_option_missing_argument() {
        let args = vec!["-s".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option '-s' requires an argument");
    }

    #[test]
    fn test_parse_signal_long_option_missing_argument() {
        let args = vec!["--signal".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "option '--signal' requires an argument"
        );
    }

    #[test]
    fn test_parse_signal_short_option_invalid_signal() {
        let args = vec!["-s".to_string(), "INVALID".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        // -s 选项的错误消息包含信号列表
        assert!(result.unwrap_err().starts_with("unknown signal INVALID; valid signals:"));
    }

    #[test]
    fn test_parse_signal_long_option_invalid_signal() {
        let args = vec!["--signal".to_string(), "999".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        // --signal 选项的错误消息包含信号列表
        assert!(result.unwrap_err().starts_with("unknown signal 999; valid signals:"));
    }

    #[test]
    fn test_parse_signal_short_format_invalid() {
        let args = vec!["-INVALID".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid signal name or number"));
    }

    // Task 3.7: 其他选项测试

    #[test]
    fn test_parse_verbose_short_option() {
        let args = vec!["-v".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
    }

    #[test]
    fn test_parse_verbose_long_option() {
        let args = vec!["--verbose".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
    }

    #[test]
    fn test_parse_verbose_default_false() {
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(!config.verbose);
    }

    #[test]
    fn test_parse_verbose_with_other_options() {
        let args = vec!["-v".to_string(), "-l".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert!(config.list_signals);
    }

    #[test]
    fn test_parse_verbose_combined_with_list() {
        let args = vec!["--verbose".to_string(), "--list".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert!(config.list_signals);
    }

    // Task 3.8: 目标解析测试

    #[test]
    fn test_parse_single_pid() {
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets.len(), 1);
        assert_eq!(config.targets[0], Target::Process(1234));
    }

    #[test]
    fn test_parse_multiple_pids() {
        let args = vec!["1234".to_string(), "5678".to_string(), "9012".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets.len(), 3);
        assert_eq!(config.targets[0], Target::Process(1234));
        assert_eq!(config.targets[1], Target::Process(5678));
        assert_eq!(config.targets[2], Target::Process(9012));
    }

    #[test]
    fn test_parse_negative_pid_process_group() {
        let args = vec!["-5678".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets.len(), 1);
        assert_eq!(config.targets[0], Target::ProcessGroup(5678));
    }

    #[test]
    fn test_parse_signal_one_as_sighup() {
        // -1 在命令行中会被解析为信号 SIGHUP（信号1）
        // 这是符合预期的行为，因为 -数字 格式优先作为信号
        let args = vec!["-1".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGHUP)
        );
        assert_eq!(config.targets.len(), 1);
        assert_eq!(config.targets[0], Target::Process(1234));
    }

    #[test]
    fn test_parse_pid_zero_invalid() {
        let args = vec!["0".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid PID: 0"));
    }

    #[test]
    fn test_parse_invalid_pid_non_numeric() {
        let args = vec!["abc".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "cannot find process \"abc\"");
    }

    #[test]
    fn test_parse_signal_and_pids() {
        let args = vec!["-9".to_string(), "1234".to_string(), "5678".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
        assert_eq!(config.targets.len(), 2);
        assert_eq!(config.targets[0], Target::Process(1234));
        assert_eq!(config.targets[1], Target::Process(5678));
    }

    #[test]
    fn test_parse_signal_option_and_pids() {
        let args = vec![
            "-s".to_string(),
            "TERM".to_string(),
            "1234".to_string(),
            "5678".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
        assert_eq!(config.targets.len(), 2);
        assert_eq!(config.targets[0], Target::Process(1234));
        assert_eq!(config.targets[1], Target::Process(5678));
    }

    #[test]
    fn test_parse_verbose_and_pids() {
        let args = vec!["-v".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert_eq!(config.targets.len(), 1);
        assert_eq!(config.targets[0], Target::Process(1234));
    }

    #[test]
    fn test_parse_mixed_targets() {
        // 测试混合目标：正数 PID 和负数 PID（进程组）
        // 注意：-1 到 -31 会被解析为信号，所以使用 -100 作为进程组示例
        let args = vec!["1234".to_string(), "-5678".to_string(), "-100".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets.len(), 3);
        assert_eq!(config.targets[0], Target::Process(1234));
        assert_eq!(config.targets[1], Target::ProcessGroup(5678));
        assert_eq!(config.targets[2], Target::ProcessGroup(100));
    }

    // Task 3.9: 配置验证测试

    #[test]
    fn test_validate_no_targets_error() {
        // 测试没有目标的配置会返回错误
        let args: Vec<String> = vec![];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not enough arguments"));
    }

    #[test]
    fn test_validate_list_mode_no_targets_ok() {
        // 测试列表模式不需要目标
        let args = vec!["-l".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_table_mode_no_targets_ok() {
        // 测试表格模式不需要目标
        let args = vec!["-L".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_query_mode_no_targets_ok() {
        // 测试查询模式不需要目标
        let args = vec!["-l".to_string(), "15".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_with_targets_ok() {
        // 测试有目标的配置验证通过
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_signal_without_targets_error() {
        // 测试只有信号没有目标会返回错误
        let args = vec!["-9".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not enough arguments"));
    }

    #[test]
    fn test_validate_verbose_without_targets_error() {
        // 测试只有 verbose 选项没有目标会返回错误
        let args = vec!["-v".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not enough arguments"));
    }

    #[test]
    fn test_validate_signal_with_targets_ok() {
        // 测试信号 + 目标的配置验证通过
        let args = vec!["-9".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
    }

    // Task 3.11: CLI 模块综合测试

    // 测试所有选项组合

    #[test]
    fn test_combination_signal_and_verbose() {
        // 测试信号 + verbose 组合
        let args = vec!["-9".to_string(), "-v".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
        assert!(config.verbose);
        assert_eq!(config.targets.len(), 1);
    }

    #[test]
    fn test_combination_long_signal_and_verbose() {
        // 测试长格式信号 + verbose 组合
        let args = vec![
            "--signal".to_string(),
            "TERM".to_string(),
            "--verbose".to_string(),
            "1234".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
        assert!(config.verbose);
    }

    #[test]
    fn test_combination_signal_multiple_targets() {
        // 测试信号 + 多个目标
        let args = vec![
            "-s".to_string(),
            "HUP".to_string(),
            "100".to_string(),
            "200".to_string(),
            "300".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGHUP)
        );
        assert_eq!(config.targets.len(), 3);
    }

    #[test]
    fn test_combination_realtime_signal_and_targets() {
        // 测试实时信号 + 目标
        let args = vec!["-SIGRTMIN+10".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(10));
        assert_eq!(config.targets.len(), 1);
    }

    #[test]
    fn test_combination_verbose_and_list() {
        // 测试 verbose + list 组合（列表模式不需要目标）
        let args = vec!["-v".to_string(), "-l".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert!(config.list_signals);
    }

    // 测试错误情况

    #[test]
    fn test_error_duplicate_signal_options() {
        // 测试信号选项后跟负数：-9 指定信号，-15 被解析为负PID（进程组15）
        let args = vec!["-9".to_string(), "-15".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        // 第一个信号应该生效
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
        // -15 应该被解析为进程组15
        assert_eq!(config.targets.len(), 2);
        assert_eq!(config.targets[0], crate::types::Target::ProcessGroup(15));
        assert_eq!(config.targets[1], crate::types::Target::Process(1234));
    }

    #[test]
    fn test_error_signal_option_then_short_format() {
        // 测试 -s 选项后跟短格式信号
        let args = vec![
            "-s".to_string(),
            "KILL".to_string(),
            "-TERM".to_string(),
            "1234".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        // 最后一个信号应该生效
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_error_invalid_pid_format() {
        // 测试无效的 PID 格式
        let args = vec!["12.34".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot find process"));
    }

    #[test]
    fn test_error_negative_zero() {
        // 测试 -0（应该被解析为无效 PID）
        let args = vec!["-0".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
    }

    #[test]
    fn test_error_very_large_pid() {
        // 测试非常大的 PID（超过 i32 范围）
        let args = vec!["999999999999".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot find process"));
    }

    #[test]
    fn test_error_mixed_valid_invalid_pids() {
        // 测试混合有效和无效的 PID
        let args = vec!["1234".to_string(), "invalid".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "cannot find process \"invalid\"");
    }

    // 测试边界条件

    #[test]
    fn test_boundary_signal_1() {
        // 测试信号 1 (SIGHUP) - 最小标准信号
        let args = vec!["-1".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGHUP)
        );
    }

    #[test]
    fn test_boundary_signal_31() {
        // 测试信号 31 (SIGSYS) - 最大标准信号
        let args = vec!["-31".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGSYS)
        );
    }

    #[test]
    fn test_boundary_signal_32() {
        // 测试信号 32 - 无效信号（在标准和实时之间的间隙）
        let args = vec!["-s".to_string(), "32".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown signal"));
    }

    #[test]
    fn test_boundary_realtime_min() {
        // 测试 SIGRTMIN (34)
        let args = vec!["-s".to_string(), "34".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(0));
    }

    #[test]
    fn test_boundary_realtime_max() {
        // 测试 SIGRTMAX (64)
        let args = vec!["-s".to_string(), "64".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(30));
    }

    #[test]
    fn test_boundary_realtime_offset_max() {
        // 测试 SIGRTMIN+30 (最大偏移量)
        let args = vec!["-SIGRTMIN+30".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.signal, crate::types::Signal::Realtime(30));
    }

    #[test]
    fn test_boundary_realtime_offset_overflow() {
        // 测试 SIGRTMIN+31 (超出范围)
        let args = vec!["-SIGRTMIN+31".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
    }

    #[test]
    fn test_boundary_pid_1() {
        // 测试 PID 1 (init 进程)
        let args = vec!["1".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets[0], Target::Process(1));
    }

    #[test]
    fn test_boundary_pid_max_i32() {
        // 测试最大 i32 PID
        let args = vec!["2147483647".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets[0], Target::Process(2147483647));
    }

    #[test]
    fn test_boundary_process_group_large() {
        // 测试大的进程组 ID
        let args = vec!["-1000000".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets[0], Target::ProcessGroup(1000000));
    }

    // 测试特殊场景

    #[test]
    fn test_special_empty_string_arg() {
        // 测试空字符串参数
        let args = vec!["".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot find process"));
    }

    #[test]
    fn test_special_whitespace_only() {
        // 测试只有空格的参数
        let args = vec!["   ".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot find process"));
    }

    #[test]
    fn test_special_signal_with_leading_zeros() {
        // 测试带前导零的信号编号
        let args = vec!["-s".to_string(), "09".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
    }

    #[test]
    fn test_special_pid_with_leading_zeros() {
        // 测试带前导零的 PID
        let args = vec!["00123".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.targets[0], Target::Process(123));
    }

    #[test]
    fn test_special_case_sensitive_signal_names() {
        // 测试信号名称的大小写敏感性（应该不区分大小写）
        let args = vec!["-s".to_string(), "term".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_special_mixed_case_signal() {
        // 测试混合大小写的信号名称
        let args = vec!["-SiGtErM".to_string(), "1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_comprehensive_all_options() {
        // 综合测试：所有选项组合
        let args = vec![
            "--verbose".to_string(),
            "--signal".to_string(),
            "KILL".to_string(),
            "1234".to_string(),
            "5678".to_string(),
        ];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.verbose);
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGKILL)
        );
        assert_eq!(config.targets.len(), 2);
        assert_eq!(config.targets[0], Target::Process(1234));
        assert_eq!(config.targets[1], Target::Process(5678));
    }

    #[test]
    fn test_comprehensive_default_signal() {
        // 测试默认信号（SIGTERM）
        let args = vec!["1234".to_string()];
        let mut parser = ArgParser::new(args.into_iter());
        let result = parser.parse();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(
            config.signal,
            crate::types::Signal::Standard(crate::types::StandardSignal::SIGTERM)
        );
    }

    #[test]
    fn test_comprehensive_list_query_all_formats() {
        // 测试列表查询的所有格式
        let test_cases = vec![
            ("15", true),         // 数字
            ("SIGTERM", true),    // 完整名称
            ("TERM", true),       // 短名称
            ("SIGRTMIN", true),   // 实时信号
            ("SIGRTMIN+5", true), // 实时信号带偏移
            ("INVALID", false),   // 无效信号
        ];

        for (signal, should_succeed) in test_cases {
            let args = vec!["-l".to_string(), signal.to_string()];
            let mut parser = ArgParser::new(args.into_iter());
            let result = parser.parse();
            assert_eq!(
                result.is_ok(),
                should_succeed,
                "Failed for signal: {signal}"
            );
        }
    }
}
