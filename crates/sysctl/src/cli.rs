//! sysctl 命令行参数解析模块
//!
//! 本模块负责解析 sysctl 命令的所有命令行参数，完全对齐 procps-ng 的行为。
//!
//! # 支持的选项
//!
//! - `-a, --all`: 显示所有内核参数
//! - `-A`: 与 -a 相同
//! - `-n, --values`: 仅显示参数值
//! - `-N, --names`: 仅显示参数名
//! - `-b, --binary`: 二进制输出（不添加换行符）
//! - `-e, --ignore`: 忽略未知键的错误
//! - `-q, --quiet`: 静默模式
//! - `-w, --write`: 写入参数值
//! - `-p, --load`: 从文件加载配置
//! - `--system`: 从系统目录加载配置
//! - `--dry-run`: 模拟运行
//! - `-h, --help`: 显示帮助信息
//! - `-V, --version`: 显示版本信息
//!
//! # 示例
//!
//! ```rust,no_run
//! use sysctl::cli;
//!
//! // 解析命令行参数
//! let cli = cli::Cli::parse_args();
//! ```

use clap::{ArgGroup, Parser};

/// 默认的 sysctl 配置文件路径
pub const DEFAULT_SYSCTL_CONF: &str = "/etc/sysctl.conf";

/// 系统配置目录列表（按优先级顺序）
///
/// 根据 procps-ng 的实现，--system 选项会按以下顺序加载配置：
/// 1. /run/sysctl.d/*.conf
/// 2. /etc/sysctl.d/*.conf
/// 3. /usr/local/lib/sysctl.d/*.conf
/// 4. /usr/lib/sysctl.d/*.conf
/// 5. /lib/sysctl.d/*.conf
/// 6. /etc/sysctl.conf
///
/// 后加载的文件会覆盖先前的值。
pub const SYSTEM_SYSCTL_DIRS: &[&str] = &[
    "/run/sysctl.d",
    "/etc/sysctl.d",
    "/usr/local/lib/sysctl.d",
    "/usr/lib/sysctl.d",
    "/lib/sysctl.d",
];

/// sysctl 命令行参数结构
///
/// 使用 clap derive 宏定义命令行参数。
#[derive(Clone, Debug, Parser)]
#[command(
    name = "sysctl",
    about = "configure kernel parameters at runtime",
    disable_help_flag = true,
    disable_version_flag = true
)]
#[command(group(ArgGroup::new("output_format").multiple(false)))]
pub struct Cli {
    /// 显示所有内核参数
    ///
    /// 对应 `-a, --all` 选项
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// 显示所有内核参数（与 -a 相同）
    ///
    /// 对应 `-A` 选项
    #[arg(short = 'A', hide = true)]
    pub all_alias_a: bool,

    /// 显示所有内核参数（与 -a 相同）
    ///
    /// 对应 `-X` 选项
    #[arg(short = 'X', hide = true)]
    pub all_alias_x: bool,

    /// 包含已弃用的参数
    ///
    /// 对应 `--deprecated` 选项
    #[arg(long = "deprecated")]
    pub deprecated: bool,

    /// 仅显示参数值
    ///
    /// 对应 `-n, --values` 选项
    #[arg(short = 'n', long = "values", group = "output_format")]
    pub values: bool,

    /// 仅显示参数名
    ///
    /// 对应 `-N, --names` 选项
    #[arg(short = 'N', long = "names", group = "output_format")]
    pub names: bool,

    /// 二进制输出（不添加换行符）
    ///
    /// 对应 `-b, --binary` 选项
    #[arg(short = 'b', long = "binary", group = "output_format")]
    pub binary: bool,

    /// 写入参数值
    ///
    /// 对应 `-w, --write` 选项
    #[arg(short = 'w', long = "write")]
    pub write: bool,

    /// 从文件加载配置
    ///
    /// 对应 `-p, --load` 选项
    /// 如果不指定文件路径，默认使用 /etc/sysctl.conf
    /// 可以多次使用此选项来加载多个配置文件
    #[arg(short = 'p', long = "load", num_args = 0..=1, default_missing_value = "", action = clap::ArgAction::Append)]
    pub load: Vec<String>,

    /// 从文件加载配置（与 -p 相同）
    ///
    /// 对应 `-f` 选项
    #[arg(short = 'f', hide = true, num_args = 0..=1, default_missing_value = "", action = clap::ArgAction::Append)]
    pub load_alias: Vec<String>,

    /// 从系统目录加载所有配置
    ///
    /// 对应 `--system` 选项
    #[arg(long = "system")]
    pub system: bool,

    /// 选择匹配表达式的设置
    ///
    /// 对应 `-r, --pattern` 选项
    /// 可以多次使用，但只有最后一个会生效（与原生 sysctl 行为一致）
    #[arg(short = 'r', long = "pattern", value_name = "PATTERN", action = clap::ArgAction::Append)]
    pub pattern: Vec<String>,

    /// 忽略未知键的错误
    ///
    /// 对应 `-e, --ignore` 选项
    #[arg(short = 'e', long = "ignore")]
    pub ignore: bool,

    /// 静默模式
    ///
    /// 对应 `-q, --quiet` 选项
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// 模拟运行
    ///
    /// 对应 `--dry-run` 选项
    #[arg(long = "dry-run")]
    pub dry_run: bool,

    /// 不执行任何操作（兼容性选项）
    ///
    /// 对应 `-o` 选项
    #[arg(short = 'o', hide = true)]
    pub obsolete_o: bool,

    /// 不执行任何操作（兼容性选项）
    ///
    /// 对应 `-x` 选项
    #[arg(short = 'x', hide = true)]
    pub obsolete_x: bool,

    /// 显示帮助信息（与 -h 相同）
    ///
    /// 对应 `-d` 选项
    #[arg(short = 'd', hide = true)]
    pub help_alias: bool,

    /// 显示帮助信息
    ///
    /// 对应 `-h, --help` 选项
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// 显示版本信息
    ///
    /// 对应 `-V, --version` 选项
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// 参数列表
    ///
    /// 可以是参数名（用于读取）或 name=value 格式（用于写入）
    #[arg(trailing_var_arg = true)]
    pub params: Vec<String>,
}

impl Cli {
    /// 解析命令行参数
    ///
    /// 从 `std::env::args()` 读取参数并解析。
    ///
    /// # 返回值
    ///
    /// 返回解析后的 `Cli` 结构
    pub fn parse_args() -> Self {
        Self::parse()
    }

    /// 从参数迭代器解析
    ///
    /// # 参数
    ///
    /// * `args` - 参数迭代器
    ///
    /// # 返回值
    ///
    /// 返回解析后的 `Cli` 结构
    pub fn parse_from_args<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::parse_from(args)
    }

    /// 尝试从参数迭代器解析
    ///
    /// # 参数
    ///
    /// * `args` - 参数迭代器
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(Cli)`，失败返回 `Err(clap::Error)`
    pub fn try_parse_from_args<I, T>(args: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::try_parse_from(args)
    }

    /// 检查是否请求显示所有参数
    ///
    /// 当 `-a`、`-A` 或 `-X` 选项被指定时返回 true
    pub fn is_display_all(&self) -> bool {
        self.all || self.all_alias_a || self.all_alias_x
    }

    /// 检查是否为写入操作
    ///
    /// 当 `-w` 选项被指定或参数中包含 `=` 时返回 true
    pub fn is_write_operation(&self) -> bool {
        self.write || self.params.iter().any(|p| p.contains('='))
    }

    /// 解析写入参数
    ///
    /// 从参数列表中解析 `name=value` 格式的写入参数。
    /// 支持多个参数同时写入。
    ///
    /// # 返回值
    ///
    /// 返回 `Ok(Vec<(String, String)>)` 包含解析后的参数名和值对，
    /// 如果解析失败返回 `Err(String)` 包含错误消息。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::cli::Cli;
    ///
    /// let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
    /// let params = cli.parse_write_params().unwrap();
    /// assert_eq!(params, vec![("kernel.hostname".to_string(), "myhost".to_string())]);
    /// ```
    pub fn parse_write_params(&self) -> Result<Vec<(String, String)>, Vec<String>> {
        let mut result = Vec::new();
        let mut errors = Vec::new();

        for param in &self.params {
            if let Some((name, value)) = parse_key_value(param) {
                result.push((name, value));
            } else if self.write {
                // 如果使用了 -w 选项但参数不包含 =，记录错误
                // 使用与原生 sysctl 一致的错误消息格式
                errors.push("command line(0): invalid syntax, continuing...".to_string());
            }
            // 如果没有使用 -w 选项且参数不包含 =，则忽略（可能是读取操作）
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(result)
    }

    /// 获取读取参数列表
    ///
    /// 从参数列表中获取不包含 `=` 的参数名，用于读取操作。
    ///
    /// # 返回值
    ///
    /// 返回参数名列表
    pub fn get_read_params(&self) -> Vec<String> {
        self.params
            .iter()
            .filter(|p| !p.contains('='))
            .cloned()
            .collect()
    }

    /// 检查是否为加载文件操作
    ///
    /// 当 `-p/--load` 或 `-f` 选项被指定时返回 true
    pub fn is_load_file(&self) -> bool {
        !self.load.is_empty() || !self.load_alias.is_empty()
    }

    /// 获取加载文件路径列表
    ///
    /// 返回要加载的配置文件路径列表。如果使用 `-p` 或 `-f` 但未指定文件，
    /// 返回默认路径 `/etc/sysctl.conf`。
    ///
    /// # 返回值
    ///
    /// 返回文件路径列表。如果没有指定任何加载选项，返回空列表。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::cli::Cli;
    ///
    /// // 使用 -p 不带参数
    /// let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
    /// assert_eq!(cli.get_load_file_paths(), vec!["/etc/sysctl.conf".to_string()]);
    ///
    /// // 使用 -p 带参数
    /// let cli = Cli::try_parse_from_args(["sysctl", "-p", "/custom/sysctl.conf"]).unwrap();
    /// assert_eq!(cli.get_load_file_paths(), vec!["/custom/sysctl.conf".to_string()]);
    ///
    /// // 使用多个 -p
    /// let cli = Cli::try_parse_from_args(["sysctl", "-p", "/file1.conf", "-p", "/file2.conf"]).unwrap();
    /// assert_eq!(cli.get_load_file_paths(), vec!["/file1.conf".to_string(), "/file2.conf".to_string()]);
    ///
    /// // 不使用 -p
    /// let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
    /// assert_eq!(cli.get_load_file_paths(), Vec::<String>::new());
    /// ```
    pub fn get_load_file_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();

        // 收集所有 -p/--load 指定的路径
        for path in &self.load {
            if path.is_empty() {
                paths.push(DEFAULT_SYSCTL_CONF.to_string());
            } else {
                paths.push(path.clone());
            }
        }

        // 收集所有 -f 指定的路径
        for path in &self.load_alias {
            if path.is_empty() {
                paths.push(DEFAULT_SYSCTL_CONF.to_string());
            } else {
                paths.push(path.clone());
            }
        }

        paths
    }

    /// 检查是否为系统加载操作
    ///
    /// 当 `--system` 选项被指定时返回 true
    pub fn is_load_system(&self) -> bool {
        self.system
    }

    /// 获取系统配置目录列表
    ///
    /// 返回 --system 选项需要加载的配置目录列表。
    /// 目录按优先级顺序排列，后加载的文件会覆盖先前的值。
    ///
    /// # 返回值
    ///
    /// 返回系统配置目录的字符串切片数组
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::cli::Cli;
    ///
    /// let dirs = Cli::get_system_config_dirs();
    /// assert!(dirs.contains(&"/etc/sysctl.d"));
    /// assert!(dirs.contains(&"/run/sysctl.d"));
    /// ```
    pub fn get_system_config_dirs() -> &'static [&'static str] {
        SYSTEM_SYSCTL_DIRS
    }

    /// 获取系统配置的默认文件路径
    ///
    /// 返回 /etc/sysctl.conf 路径，这是 --system 选项最后加载的文件。
    ///
    /// # 返回值
    ///
    /// 返回默认配置文件路径
    pub fn get_system_default_conf() -> &'static str {
        DEFAULT_SYSCTL_CONF
    }

    /// 检查是否为模拟运行模式
    ///
    /// 当 `--dry-run` 选项被指定时返回 true。
    /// 在模拟运行模式下，显示将要执行的操作但不实际执行写入。
    ///
    /// # 返回值
    ///
    /// 如果指定了 `--dry-run` 选项，返回 `true`；否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::cli::Cli;
    ///
    /// let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-w", "kernel.hostname=test"]).unwrap();
    /// assert!(cli.is_dry_run());
    ///
    /// let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=test"]).unwrap();
    /// assert!(!cli.is_dry_run());
    /// ```
    pub fn is_dry_run(&self) -> bool {
        self.dry_run
    }
}

/// 解析 `name=value` 格式的字符串
///
/// # 参数
///
/// * `s` - 要解析的字符串
///
/// # 返回值
///
/// 如果字符串包含 `=`，返回 `Some((name, value))`；否则返回 `None`。
/// 参数名会被规范化（斜杠转换为点号）。
///
/// # 示例
///
/// ```rust
/// use sysctl::cli::parse_key_value;
///
/// assert_eq!(
///     parse_key_value("kernel.hostname=myhost"),
///     Some(("kernel.hostname".to_string(), "myhost".to_string()))
/// );
/// assert_eq!(
///     parse_key_value("kernel/hostname=myhost"),
///     Some(("kernel.hostname".to_string(), "myhost".to_string()))
/// );
/// assert_eq!(parse_key_value("kernel.hostname"), None);
/// ```
pub fn parse_key_value(s: &str) -> Option<(String, String)> {
    let pos = s.find('=')?;
    let name = s[..pos].trim();
    let value = s[pos + 1..].to_string();

    if name.is_empty() {
        return None;
    }

    // 规范化参数名：将斜杠转换为点号
    let normalized_name = name.replace('/', ".");

    Some((normalized_name, value))
}

/// 解析命令行参数并构建 Config
///
/// 从命令行参数解析并构建运行时配置。
/// 处理参数冲突和验证。
///
/// # 返回值
///
/// 成功返回 `Ok(Config)`，失败返回 `Err(SysctlError)`
///
/// # 示例
///
/// ```rust,no_run
/// use sysctl::cli;
///
/// // 解析命令行参数并获取配置
/// let config = cli::parse().expect("Failed to parse arguments");
/// ```
pub fn parse() -> Result<crate::config::Config, crate::error::SysctlError> {
    let args: Vec<String> = std::env::args().collect();
    parse_from(&args)
}

/// 预处理命令行参数
///
/// 1. 移除重复的 `-w` 和 `--write` 选项，只保留第一个
/// 2. 将选项（如 `--dry-run`）移到位置参数之前，避免被 `trailing_var_arg` 捕获
///
/// 这是为了兼容系统 sysctl 的行为，它允许多次使用 `-w` 选项。
///
/// # 参数
///
/// * `args` - 原始参数迭代器
///
/// # 返回值
///
/// 返回预处理后的参数列表
fn preprocess_args<I, T>(args: I) -> Vec<String>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|a| a.into().to_string_lossy().to_string())
        .collect();

    let mut options = Vec::new(); // 选项参数
    let mut positional = Vec::new(); // 位置参数
    let mut seen_write = false;
    let mut i = 0;

    // 第一个参数是程序名
    if !args.is_empty() {
        options.push(args[0].clone());
        i = 1;
    }

    // 需要参数的选项列表
    let short_options_with_args = ["-p", "-f", "-r"];
    let long_options_with_args = ["--load", "--pattern"];

    while i < args.len() {
        let arg = &args[i];

        // 检查是否是选项
        if arg.starts_with('-') {
            // 处理 -w/--write 的重复
            if arg == "-w" || arg == "--write" {
                if !seen_write {
                    options.push(arg.clone());
                    seen_write = true;
                }
                // 跳过重复的 -w/--write 选项
            } else if arg.starts_with("--") && arg.contains('=') {
                // 长选项带值（如 --load=/path）
                options.push(arg.clone());
            } else if arg.starts_with("--") {
                // 长选项（如 --dry-run, --system, --load）
                options.push(arg.clone());
                // 检查是否是需要参数的长选项
                if long_options_with_args.contains(&arg.as_str()) && i + 1 < args.len() {
                    let next_arg = &args[i + 1];
                    // 如果下一个参数不是选项，则作为当前选项的参数
                    if !next_arg.starts_with('-') {
                        i += 1;
                        options.push(args[i].clone());
                    }
                }
            } else if arg.len() == 2 {
                // 短选项（如 -q, -e, -p）
                options.push(arg.clone());
                // 检查是否是需要参数的选项
                if short_options_with_args.contains(&arg.as_str()) && i + 1 < args.len() {
                    let next_arg = &args[i + 1];
                    // 如果下一个参数不是选项，则作为当前选项的参数
                    if !next_arg.starts_with('-') {
                        i += 1;
                        options.push(args[i].clone());
                    }
                }
            } else if arg.len() > 2 && arg.chars().nth(1).unwrap() != '-' {
                // 组合短选项（如 -qe）
                options.push(arg.clone());
            } else {
                // 其他情况，当作位置参数
                positional.push(arg.clone());
            }
        } else {
            // 不以 - 开头，是位置参数
            positional.push(arg.clone());
        }

        i += 1;
    }

    // 合并：选项在前，位置参数在后
    options.extend(positional);
    options
}

/// 从参数迭代器解析并构建 Config
///
/// # 参数
///
/// * `args` - 参数迭代器
///
/// # 返回值
///
/// 成功返回 `Ok(Config)`，失败返回 `Err(SysctlError)`
///
/// # 示例
///
/// ```rust
/// use sysctl::cli;
///
/// let config = cli::parse_from(&["sysctl", "-a"]).expect("Failed to parse");
/// ```
pub fn parse_from<I, T>(args: I) -> Result<crate::config::Config, crate::error::SysctlError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    use crate::config::Config;
    use crate::error::SysctlError;
    use crate::types::OutputMode;

    // 预处理参数，移除重复的 -w/--write 选项
    let preprocessed_args = preprocess_args(args);

    let cli = match Cli::try_parse_from(&preprocessed_args) {
        Ok(cli) => cli,
        Err(e) => {
            return Err(SysctlError::Parse {
                message: e.to_string(),
            });
        }
    };

    // 处理帮助和版本选项（这些会提前退出，不返回 Config）
    if cli.help || cli.help_alias {
        print_help();
        std::process::exit(0);
    }

    if cli.version {
        print_version();
        std::process::exit(0);
    }

    // 检查 -N 和 -q 不能共存
    if cli.names && cli.quiet {
        return Err(SysctlError::Parse {
            message: "options -N and -q cannot coexist".to_string(),
        });
    }

    // 确定输出模式
    let output_mode = if cli.values {
        OutputMode::ValuesOnly
    } else if cli.names {
        OutputMode::NamesOnly
    } else if cli.binary {
        OutputMode::Binary
    } else {
        OutputMode::Standard
    };

    // 确定操作类型
    let operation = determine_operation(&cli)?;

    // 构建配置
    let config = Config::new(
        operation,
        output_mode,
        cli.ignore,
        cli.quiet,
        cli.dry_run,
        cli.deprecated,
    );

    Ok(config)
}

/// 确定操作类型
///
/// 根据 CLI 参数确定要执行的操作类型。
/// 处理操作之间的优先级和冲突。
///
/// 优先级顺序：
/// 1. --system（从系统目录加载）
/// 2. -p/--load（从文件加载）
/// 3. -a/-A（显示所有参数）
/// 4. 写入操作（参数包含 = 或使用 -w）
/// 5. 读取操作（指定参数名）
/// 6. 如果使用了 -r 但没有其他参数，报错
/// 7. 默认报错（没有指定任何变量）
fn determine_operation(cli: &Cli) -> Result<crate::types::Operation, crate::error::SysctlError> {
    use crate::error::SysctlError;
    use crate::types::Operation;

    // 优先级 1: --system
    if cli.system {
        return Ok(Operation::LoadSystem);
    }

    // 优先级 2: -p/--load
    if cli.is_load_file() {
        let paths = cli.get_load_file_paths();
        return Ok(Operation::LoadFile(paths));
    }

    // 优先级 3: -a/-A（显示所有参数）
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
                message: "no variables specified for write operation".to_string(),
            });
        }

        return Ok(Operation::Write(write_params));
    }

    // 优先级 5: 读取操作或 -r 选项
    // 注意：当使用 -r 选项时，额外的参数会被忽略（与原生 sysctl 行为一致）
    // 例如：sysctl -r "kernel.*" vm.swappiness
    // 原生 sysctl 会忽略 vm.swappiness，不输出任何内容
    let read_params = cli.get_read_params();
    if !read_params.is_empty() {
        // 如果使用了 -r 选项，忽略所有参数（与原生 sysctl 行为一致）
        // 返回空的读取操作，这样不会输出任何内容
        if !cli.pattern.is_empty() {
            return Ok(Operation::Read(Vec::new()));
        }
        return Ok(Operation::Read(read_params));
    }

    // 默认: 没有指定任何变量，报错
    // 与原生 sysctl 行为一致
    // 注意：即使使用了 -r 选项，如果没有其他参数也会报错
    Err(SysctlError::Parse {
        message: "no variables specified".to_string(),
    })
}

/// 打印帮助信息
///
/// 输出与上游 procps-ng sysctl 一致的帮助信息格式。
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " sysctl [options] [variable[=value] ...]",
        "",
        "Options:",
        "  -a, --all            display all variables",
        "  -A                   alias of -a",
        "  -X                   alias of -a",
        "      --deprecated     include deprecated parameters to listing",
        "      --dry-run        Print the key and values but do not write",
        "  -b, --binary         print value without new line",
        "  -e, --ignore         ignore unknown variables errors",
        "  -N, --names          print variable names without values",
        "  -n, --values         print only values of the given variable(s)",
        "  -p, --load[=<file>]  read values from file",
        "  -f                   alias of -p",
        "      --system         read values from all system directories",
        "  -r, --pattern <expression>",
        "                       select setting that match expression",
        "  -q, --quiet          do not echo variable set",
        "  -w, --write          enable writing a value to variable",
        "  -o                   does nothing",
        "  -x                   does nothing",
        "  -d                   alias of -h",
        "",
        " -h, --help     display this help and exit",
        " -V, --version  output version information and exit",
        "",
        "For more details see sysctl(8).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印版本信息
///
/// 输出版本信息，使用 Cargo 包版本。
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== parse_key_value 测试 ====================

    #[test]
    fn test_parse_key_value_simple() {
        let result = parse_key_value("kernel.hostname=myhost");
        assert_eq!(
            result,
            Some(("kernel.hostname".to_string(), "myhost".to_string()))
        );
    }

    #[test]
    fn test_parse_key_value_with_slash() {
        let result = parse_key_value("kernel/hostname=myhost");
        assert_eq!(
            result,
            Some(("kernel.hostname".to_string(), "myhost".to_string()))
        );
    }

    #[test]
    fn test_parse_key_value_nested() {
        let result = parse_key_value("net.ipv4.ip_forward=1");
        assert_eq!(
            result,
            Some(("net.ipv4.ip_forward".to_string(), "1".to_string()))
        );
    }

    #[test]
    fn test_parse_key_value_empty_value() {
        let result = parse_key_value("kernel.hostname=");
        assert_eq!(
            result,
            Some(("kernel.hostname".to_string(), "".to_string()))
        );
    }

    #[test]
    fn test_parse_key_value_value_with_equals() {
        // 值中包含等号的情况
        let result = parse_key_value("kernel.param=value=with=equals");
        assert_eq!(
            result,
            Some(("kernel.param".to_string(), "value=with=equals".to_string()))
        );
    }

    #[test]
    fn test_parse_key_value_no_equals() {
        let result = parse_key_value("kernel.hostname");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_key_value_empty_name() {
        let result = parse_key_value("=value");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_key_value_whitespace_name() {
        let result = parse_key_value("  kernel.hostname  =myhost");
        assert_eq!(
            result,
            Some(("kernel.hostname".to_string(), "myhost".to_string()))
        );
    }

    // ==================== is_write_operation 测试 ====================

    #[test]
    fn test_is_write_operation_with_flag() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.is_write_operation());
    }

    #[test]
    fn test_is_write_operation_without_flag_with_equals() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.is_write_operation());
    }

    #[test]
    fn test_is_write_operation_read_only() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        assert!(!cli.is_write_operation());
    }

    // ==================== parse_write_params 测试 ====================

    #[test]
    fn test_parse_write_params_single() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        let params = cli.parse_write_params().unwrap();
        assert_eq!(
            params,
            vec![("kernel.hostname".to_string(), "myhost".to_string())]
        );
    }

    #[test]
    fn test_parse_write_params_multiple() {
        let cli = Cli::try_parse_from_args([
            "sysctl",
            "-w",
            "kernel.hostname=myhost",
            "net.ipv4.ip_forward=1",
        ])
        .unwrap();
        let params = cli.parse_write_params().unwrap();
        assert_eq!(
            params,
            vec![
                ("kernel.hostname".to_string(), "myhost".to_string()),
                ("net.ipv4.ip_forward".to_string(), "1".to_string()),
            ]
        );
    }

    #[test]
    fn test_parse_write_params_without_flag() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname=myhost"]).unwrap();
        let params = cli.parse_write_params().unwrap();
        assert_eq!(
            params,
            vec![("kernel.hostname".to_string(), "myhost".to_string())]
        );
    }

    #[test]
    fn test_parse_write_params_with_flag_missing_equals() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname"]).unwrap();
        let result = cli.parse_write_params();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(!errors.is_empty());
        assert!(errors[0].contains("invalid syntax"));
    }

    #[test]
    fn test_parse_write_params_mixed_with_flag() {
        // 使用 -w 时，所有参数都必须是 name=value 格式
        let cli =
            Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost", "kernel.ostype"])
                .unwrap();
        let result = cli.parse_write_params();
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_write_params_slash_separator() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel/hostname=myhost"]).unwrap();
        let params = cli.parse_write_params().unwrap();
        assert_eq!(
            params,
            vec![("kernel.hostname".to_string(), "myhost".to_string())]
        );
    }

    // ==================== get_read_params 测试 ====================

    #[test]
    fn test_get_read_params_single() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        let params = cli.get_read_params();
        assert_eq!(params, vec!["kernel.hostname".to_string()]);
    }

    #[test]
    fn test_get_read_params_multiple() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype"]).unwrap();
        let params = cli.get_read_params();
        assert_eq!(
            params,
            vec!["kernel.hostname".to_string(), "kernel.ostype".to_string()]
        );
    }

    #[test]
    fn test_get_read_params_filters_write_params() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype=Linux"]).unwrap();
        let params = cli.get_read_params();
        assert_eq!(params, vec!["kernel.hostname".to_string()]);
    }

    #[test]
    fn test_get_read_params_empty() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        let params = cli.get_read_params();
        assert!(params.is_empty());
    }

    // ==================== Cli 解析测试 ====================

    #[test]
    fn test_cli_default() {
        let cli = Cli::try_parse_from_args(["sysctl"]).unwrap();
        assert!(!cli.all);
        assert!(!cli.all_alias_a);
        assert!(!cli.all_alias_x);
        assert!(!cli.deprecated);
        assert!(!cli.values);
        assert!(!cli.names);
        assert!(!cli.binary);
        assert!(!cli.write);
        assert!(cli.load.is_empty());
        assert!(cli.load_alias.is_empty());
        assert!(!cli.system);
        assert!(cli.pattern.is_empty());
        assert!(!cli.ignore);
        assert!(!cli.quiet);
        assert!(!cli.dry_run);
        assert!(!cli.obsolete_o);
        assert!(!cli.obsolete_x);
        assert!(!cli.help_alias);
        assert!(!cli.help);
        assert!(!cli.version);
        assert!(cli.params.is_empty());
    }

    #[test]
    fn test_cli_all_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(cli.all);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_all_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--all"]).unwrap();
        assert!(cli.all);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_all_alias() {
        let cli = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        assert!(cli.all_alias_a);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_all_alias_x() {
        let cli = Cli::try_parse_from_args(["sysctl", "-X"]).unwrap();
        assert!(cli.all_alias_x);
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_cli_deprecated() {
        let cli = Cli::try_parse_from_args(["sysctl", "--deprecated", "-a"]).unwrap();
        assert!(cli.deprecated);
    }

    #[test]
    fn test_cli_values_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-n", "kernel.hostname"]).unwrap();
        assert!(cli.values);
        assert!(!cli.names);
    }

    #[test]
    fn test_cli_values_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--values", "kernel.hostname"]).unwrap();
        assert!(cli.values);
    }

    #[test]
    fn test_cli_names_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-N", "kernel.hostname"]).unwrap();
        assert!(cli.names);
        assert!(!cli.values);
    }

    #[test]
    fn test_cli_names_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--names", "kernel.hostname"]).unwrap();
        assert!(cli.names);
    }

    #[test]
    fn test_cli_binary_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-b", "kernel.hostname"]).unwrap();
        assert!(cli.binary);
    }

    #[test]
    fn test_cli_binary_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--binary", "kernel.hostname"]).unwrap();
        assert!(cli.binary);
    }

    #[test]
    fn test_cli_output_format_mutual_exclusion() {
        // -n 和 -N 不能同时使用
        let result = Cli::try_parse_from_args(["sysctl", "-n", "-N", "kernel.hostname"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_output_format_mutual_exclusion_binary() {
        // -n 和 -b 不能同时使用
        let result = Cli::try_parse_from_args(["sysctl", "-n", "-b", "kernel.hostname"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_write_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.write);
    }

    #[test]
    fn test_cli_write_long() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "--write", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.write);
    }

    #[test]
    fn test_cli_load_short_no_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
        assert!(!cli.load.is_empty());
        assert_eq!(cli.load, vec![""]);
    }

    #[test]
    fn test_cli_load_short_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "/etc/sysctl.conf"]).unwrap();
        assert!(!cli.load.is_empty());
        assert_eq!(cli.load, vec!["/etc/sysctl.conf"]);
    }

    #[test]
    fn test_cli_load_alias_f_no_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-f"]).unwrap();
        assert!(!cli.load_alias.is_empty());
        assert_eq!(cli.load_alias, vec![""]);
    }

    #[test]
    fn test_cli_load_alias_f_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-f", "/custom/sysctl.conf"]).unwrap();
        assert!(!cli.load_alias.is_empty());
        assert_eq!(cli.load_alias, vec!["/custom/sysctl.conf"]);
    }

    #[test]
    fn test_cli_load_long_no_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load"]).unwrap();
        assert!(!cli.load.is_empty());
        assert_eq!(cli.load, vec![""]);
    }

    #[test]
    fn test_cli_load_long_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load=/etc/sysctl.conf"]).unwrap();
        assert!(!cli.load.is_empty());
        assert_eq!(cli.load, vec!["/etc/sysctl.conf"]);
    }

    // ==================== is_load_file 测试 ====================

    #[test]
    fn test_is_load_file_true() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
        assert!(cli.is_load_file());
    }

    #[test]
    fn test_is_load_file_true_with_path() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "/custom/path.conf"]).unwrap();
        assert!(cli.is_load_file());
    }

    #[test]
    fn test_is_load_file_false() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(!cli.is_load_file());
    }

    // ==================== get_load_file_paths 测试 ====================

    #[test]
    fn test_get_load_file_paths_default() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/etc/sysctl.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_custom() {
        let cli = Cli::try_parse_from_args(["sysctl", "-p", "/custom/sysctl.conf"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/custom/sysctl.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_long_option() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/etc/sysctl.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_long_option_with_equals() {
        let cli = Cli::try_parse_from_args(["sysctl", "--load=/custom/path.conf"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/custom/path.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_f_alias() {
        let cli = Cli::try_parse_from_args(["sysctl", "-f"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/etc/sysctl.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_f_alias_with_file() {
        let cli = Cli::try_parse_from_args(["sysctl", "-f", "/custom/path.conf"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/custom/path.conf".to_string()]
        );
    }

    #[test]
    fn test_get_load_file_paths_none() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert_eq!(cli.get_load_file_paths(), Vec::<String>::new());
    }

    #[test]
    fn test_get_load_file_paths_multiple() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "-p", "/file1.conf", "-p", "/file2.conf"]).unwrap();
        assert_eq!(
            cli.get_load_file_paths(),
            vec!["/file1.conf".to_string(), "/file2.conf".to_string()]
        );
    }

    #[test]
    fn test_cli_system() {
        let cli = Cli::try_parse_from_args(["sysctl", "--system"]).unwrap();
        assert!(cli.system);
    }

    #[test]
    fn test_is_load_system_true() {
        let cli = Cli::try_parse_from_args(["sysctl", "--system"]).unwrap();
        assert!(cli.is_load_system());
    }

    #[test]
    fn test_is_load_system_false() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(!cli.is_load_system());
    }

    #[test]
    fn test_get_system_config_dirs() {
        let dirs = Cli::get_system_config_dirs();
        assert!(!dirs.is_empty());
        assert!(dirs.contains(&"/run/sysctl.d"));
        assert!(dirs.contains(&"/etc/sysctl.d"));
        assert!(dirs.contains(&"/usr/local/lib/sysctl.d"));
        assert!(dirs.contains(&"/usr/lib/sysctl.d"));
        assert!(dirs.contains(&"/lib/sysctl.d"));
    }

    #[test]
    fn test_get_system_config_dirs_order() {
        let dirs = Cli::get_system_config_dirs();
        // 验证目录顺序（按 procps-ng 的优先级）
        assert_eq!(dirs[0], "/run/sysctl.d");
        assert_eq!(dirs[1], "/etc/sysctl.d");
        assert_eq!(dirs[2], "/usr/local/lib/sysctl.d");
        assert_eq!(dirs[3], "/usr/lib/sysctl.d");
        assert_eq!(dirs[4], "/lib/sysctl.d");
    }

    #[test]
    fn test_get_system_default_conf() {
        let conf = Cli::get_system_default_conf();
        assert_eq!(conf, "/etc/sysctl.conf");
    }

    #[test]
    fn test_system_with_other_options() {
        // --system 可以与其他选项组合使用
        let cli = Cli::try_parse_from_args(["sysctl", "--system", "-q"]).unwrap();
        assert!(cli.system);
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_ignore_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-e", "kernel.hostname"]).unwrap();
        assert!(cli.ignore);
    }

    #[test]
    fn test_cli_ignore_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--ignore", "kernel.hostname"]).unwrap();
        assert!(cli.ignore);
    }

    #[test]
    fn test_cli_quiet_short() {
        let cli =
            Cli::try_parse_from_args(["sysctl", "-q", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_quiet_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--quiet", "-w", "kernel.hostname=myhost"])
            .unwrap();
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_dry_run() {
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-w", "kernel.hostname=myhost"])
            .unwrap();
        assert!(cli.dry_run);
    }

    // ==================== is_dry_run 测试 ====================

    #[test]
    fn test_is_dry_run_true() {
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-w", "kernel.hostname=myhost"])
            .unwrap();
        assert!(cli.is_dry_run());
    }

    #[test]
    fn test_is_dry_run_false() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(!cli.is_dry_run());
    }

    #[test]
    fn test_dry_run_with_load() {
        // --dry-run 可以与 -p 组合使用
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "-p"]).unwrap();
        assert!(cli.is_dry_run());
        assert!(cli.is_load_file());
    }

    #[test]
    fn test_dry_run_with_system() {
        // --dry-run 可以与 --system 组合使用
        let cli = Cli::try_parse_from_args(["sysctl", "--dry-run", "--system"]).unwrap();
        assert!(cli.is_dry_run());
        assert!(cli.is_load_system());
    }

    #[test]
    fn test_dry_run_with_quiet() {
        // --dry-run 可以与 -q 组合使用
        let cli =
            Cli::try_parse_from_args(["sysctl", "--dry-run", "-q", "-w", "kernel.hostname=myhost"])
                .unwrap();
        assert!(cli.is_dry_run());
        assert!(cli.quiet);
    }

    #[test]
    fn test_cli_help_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--help"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_cli_help_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-h"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_cli_version_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-V"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_cli_version_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--version"]).unwrap();
        assert!(cli.version);
    }

    #[test]
    fn test_cli_params_single() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname"]);
    }

    #[test]
    fn test_cli_params_multiple() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname", "kernel.ostype"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname", "kernel.ostype"]);
    }

    #[test]
    fn test_cli_params_with_value() {
        let cli = Cli::try_parse_from_args(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        assert_eq!(cli.params, vec!["kernel.hostname=myhost"]);
    }

    #[test]
    fn test_cli_combined_options() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "-n"]).unwrap();
        assert!(cli.all);
        assert!(cli.values);
    }

    #[test]
    fn test_cli_all_with_ignore() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a", "-e"]).unwrap();
        assert!(cli.all);
        assert!(cli.ignore);
    }

    // ==================== 帮助和版本测试 ====================

    #[test]
    fn test_print_help_no_panic() {
        print_help();
    }

    #[test]
    fn test_print_version_no_panic() {
        print_version();
    }

    // ==================== is_display_all 测试 ====================

    #[test]
    fn test_is_display_all_false() {
        let cli = Cli::try_parse_from_args(["sysctl", "kernel.hostname"]).unwrap();
        assert!(!cli.is_display_all());
    }

    #[test]
    fn test_is_display_all_with_a() {
        let cli = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_is_display_all_with_big_a() {
        let cli = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        assert!(cli.is_display_all());
    }

    #[test]
    fn test_is_display_all_with_big_x() {
        let cli = Cli::try_parse_from_args(["sysctl", "-X"]).unwrap();
        assert!(cli.is_display_all());
    }

    // ==================== 新选项测试 ====================

    #[test]
    fn test_cli_pattern_short() {
        let cli = Cli::try_parse_from_args(["sysctl", "-r", "kernel.*"]).unwrap();
        assert_eq!(cli.pattern, vec!["kernel.*".to_string()]);
    }

    #[test]
    fn test_cli_pattern_long() {
        let cli = Cli::try_parse_from_args(["sysctl", "--pattern", "net.*"]).unwrap();
        assert_eq!(cli.pattern, vec!["net.*".to_string()]);
    }

    #[test]
    fn test_cli_obsolete_o() {
        let cli = Cli::try_parse_from_args(["sysctl", "-o", "kernel.hostname"]).unwrap();
        assert!(cli.obsolete_o);
    }

    #[test]
    fn test_cli_obsolete_x() {
        let cli = Cli::try_parse_from_args(["sysctl", "-x", "kernel.hostname"]).unwrap();
        assert!(cli.obsolete_x);
    }

    #[test]
    fn test_cli_help_alias_d() {
        let cli = Cli::try_parse_from_args(["sysctl", "-d"]).unwrap();
        assert!(cli.help_alias);
    }

    #[test]
    fn test_cli_all_aliases_equivalence() {
        let cli_a = Cli::try_parse_from_args(["sysctl", "-a"]).unwrap();
        let cli_big_a = Cli::try_parse_from_args(["sysctl", "-A"]).unwrap();
        let cli_big_x = Cli::try_parse_from_args(["sysctl", "-X"]).unwrap();

        assert!(cli_a.is_display_all());
        assert!(cli_big_a.is_display_all());
        assert!(cli_big_x.is_display_all());
    }

    #[test]
    fn test_cli_load_aliases_equivalence() {
        let cli_p = Cli::try_parse_from_args(["sysctl", "-p", "/test.conf"]).unwrap();
        let cli_f = Cli::try_parse_from_args(["sysctl", "-f", "/test.conf"]).unwrap();

        assert_eq!(cli_p.get_load_file_paths(), vec!["/test.conf".to_string()]);
        assert_eq!(cli_f.get_load_file_paths(), vec!["/test.conf".to_string()]);
    }

    // ==================== parse_from 测试 ====================

    #[test]
    fn test_parse_from_no_args_error() {
        // 当没有任何参数时，应该报错 "no variables specified"
        // 与原生 sysctl 行为一致
        let result = parse_from(["sysctl"]);
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(matches!(e, crate::error::SysctlError::Parse { .. }));
        }
    }

    #[test]
    fn test_parse_from_display_all_explicit() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "-a"]).unwrap();
        assert!(matches!(config.operation, Operation::DisplayAll));
    }

    #[test]
    fn test_parse_from_display_all_alias() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "-A"]).unwrap();
        assert!(matches!(config.operation, Operation::DisplayAll));
    }

    #[test]
    fn test_parse_from_read_single() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "kernel.hostname"]).unwrap();
        match config.operation {
            Operation::Read(params) => {
                assert_eq!(params, vec!["kernel.hostname".to_string()]);
            }
            _ => panic!("Expected Read operation"),
        }
    }

    #[test]
    fn test_parse_from_read_multiple() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "kernel.hostname", "kernel.ostype"]).unwrap();
        match config.operation {
            Operation::Read(params) => {
                assert_eq!(
                    params,
                    vec!["kernel.hostname".to_string(), "kernel.ostype".to_string()]
                );
            }
            _ => panic!("Expected Read operation"),
        }
    }

    #[test]
    fn test_parse_from_write_with_flag() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "-w", "kernel.hostname=myhost"]).unwrap();
        match config.operation {
            Operation::Write(params) => {
                assert_eq!(
                    params,
                    vec![("kernel.hostname".to_string(), "myhost".to_string())]
                );
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_parse_from_write_without_flag() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "kernel.hostname=myhost"]).unwrap();
        match config.operation {
            Operation::Write(params) => {
                assert_eq!(
                    params,
                    vec![("kernel.hostname".to_string(), "myhost".to_string())]
                );
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_parse_from_write_multiple() {
        use crate::types::Operation;

        let config = parse_from([
            "sysctl",
            "-w",
            "kernel.hostname=myhost",
            "net.ipv4.ip_forward=1",
        ])
        .unwrap();
        match config.operation {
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
    fn test_parse_from_load_file_default() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "-p"]).unwrap();
        match config.operation {
            Operation::LoadFile(paths) => {
                assert_eq!(paths, vec!["/etc/sysctl.conf".to_string()]);
            }
            _ => panic!("Expected LoadFile operation"),
        }
    }

    #[test]
    fn test_parse_from_load_file_custom() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "-p", "/custom/sysctl.conf"]).unwrap();
        match config.operation {
            Operation::LoadFile(paths) => {
                assert_eq!(paths, vec!["/custom/sysctl.conf".to_string()]);
            }
            _ => panic!("Expected LoadFile operation"),
        }
    }

    #[test]
    fn test_parse_from_load_system() {
        use crate::types::Operation;

        let config = parse_from(["sysctl", "--system"]).unwrap();
        assert!(matches!(config.operation, Operation::LoadSystem));
    }

    #[test]
    fn test_parse_from_output_mode_values() {
        use crate::types::OutputMode;

        let config = parse_from(["sysctl", "-n", "kernel.hostname"]).unwrap();
        assert!(matches!(config.output_mode, OutputMode::ValuesOnly));
    }

    #[test]
    fn test_parse_from_output_mode_names() {
        use crate::types::OutputMode;

        let config = parse_from(["sysctl", "-N", "kernel.hostname"]).unwrap();
        assert!(matches!(config.output_mode, OutputMode::NamesOnly));
    }

    #[test]
    fn test_parse_from_output_mode_binary() {
        use crate::types::OutputMode;

        let config = parse_from(["sysctl", "-b", "kernel.hostname"]).unwrap();
        assert!(matches!(config.output_mode, OutputMode::Binary));
    }

    #[test]
    fn test_parse_from_ignore_errors() {
        let config = parse_from(["sysctl", "-e", "kernel.hostname"]).unwrap();
        assert!(config.ignore_errors);
    }

    #[test]
    fn test_parse_from_quiet() {
        let config = parse_from(["sysctl", "-q", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(config.quiet);
    }

    #[test]
    fn test_parse_from_dry_run() {
        let config = parse_from(["sysctl", "--dry-run", "-w", "kernel.hostname=myhost"]).unwrap();
        assert!(config.dry_run);
    }

    #[test]
    fn test_parse_from_combined_options() {
        use crate::types::OutputMode;

        let config = parse_from(["sysctl", "-a", "-n", "-e"]).unwrap();
        assert!(config.operation.is_display_all());
        assert!(matches!(config.output_mode, OutputMode::ValuesOnly));
        assert!(config.ignore_errors);
    }

    #[test]
    fn test_parse_from_write_with_quiet_and_dry_run() {
        use crate::types::Operation;

        let config =
            parse_from(["sysctl", "-q", "--dry-run", "-w", "kernel.hostname=myhost"]).unwrap();
        match config.operation {
            Operation::Write(_) => {}
            _ => panic!("Expected Write operation"),
        }
        assert!(config.quiet);
        assert!(config.dry_run);
    }

    #[test]
    fn test_parse_from_invalid_option() {
        let result = parse_from(["sysctl", "--invalid-option"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_from_write_missing_value() {
        // 使用 -w 但参数不包含 =
        let result = parse_from(["sysctl", "-w", "kernel.hostname"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_from_priority_system_over_load() {
        use crate::types::Operation;

        // --system 优先级高于 -p
        let config = parse_from(["sysctl", "--system", "-p"]).unwrap();
        assert!(matches!(config.operation, Operation::LoadSystem));
    }

    #[test]
    fn test_parse_from_priority_load_over_all() {
        use crate::types::Operation;

        // -p 优先级高于 -a
        let config = parse_from(["sysctl", "-p", "-a"]).unwrap();
        assert!(matches!(config.operation, Operation::LoadFile(_)));
    }

    #[test]
    fn test_parse_from_priority_all_over_read() {
        use crate::types::Operation;

        // -a 优先级高于读取参数
        let config = parse_from(["sysctl", "-a", "kernel.hostname"]).unwrap();
        assert!(matches!(config.operation, Operation::DisplayAll));
    }

    #[test]
    fn test_parse_from_slash_separator_in_write() {
        use crate::types::Operation;

        // 斜杠分隔的参数名应被规范化为点号
        let config = parse_from(["sysctl", "-w", "kernel/hostname=myhost"]).unwrap();
        match config.operation {
            Operation::Write(params) => {
                assert_eq!(params[0].0, "kernel.hostname");
            }
            _ => panic!("Expected Write operation"),
        }
    }

    // ==================== preprocess_args 测试 ====================

    #[test]
    fn test_preprocess_args_no_write() {
        let args = preprocess_args(["sysctl", "-a"]);
        assert_eq!(args, vec!["sysctl", "-a"]);
    }

    #[test]
    fn test_preprocess_args_single_write() {
        let args = preprocess_args(["sysctl", "-w", "kernel.hostname=myhost"]);
        assert_eq!(args, vec!["sysctl", "-w", "kernel.hostname=myhost"]);
    }

    #[test]
    fn test_preprocess_args_multiple_write_short() {
        // 多个 -w 选项应该只保留第一个
        let args = preprocess_args(["sysctl", "-w", "param1=value1", "-w", "param2=value2"]);
        assert_eq!(args, vec!["sysctl", "-w", "param1=value1", "param2=value2"]);
    }

    #[test]
    fn test_preprocess_args_multiple_write_long() {
        // 多个 --write 选项应该只保留第一个
        let args = preprocess_args([
            "sysctl",
            "--write",
            "param1=value1",
            "--write",
            "param2=value2",
        ]);
        assert_eq!(
            args,
            vec!["sysctl", "--write", "param1=value1", "param2=value2"]
        );
    }

    #[test]
    fn test_preprocess_args_mixed_write_options() {
        // 混合使用 -w 和 --write 应该只保留第一个
        let args = preprocess_args(["sysctl", "-w", "param1=value1", "--write", "param2=value2"]);
        assert_eq!(args, vec!["sysctl", "-w", "param1=value1", "param2=value2"]);
    }

    #[test]
    fn test_preprocess_args_write_with_other_options() {
        // -w 与其他选项组合
        let args = preprocess_args(["sysctl", "-q", "-w", "param1=value1", "-w", "param2=value2"]);
        assert_eq!(
            args,
            vec!["sysctl", "-q", "-w", "param1=value1", "param2=value2"]
        );
    }

    #[test]
    fn test_preprocess_args_three_write_options() {
        // 三个 -w 选项
        let args = preprocess_args(["sysctl", "-w", "p1=v1", "-w", "p2=v2", "-w", "p3=v3"]);
        assert_eq!(args, vec!["sysctl", "-w", "p1=v1", "p2=v2", "p3=v3"]);
    }

    #[test]
    fn test_preprocess_args_preserves_order() {
        // 确保选项被移到位置参数之前，但选项之间的相对顺序被保留
        let args = preprocess_args(["sysctl", "--dry-run", "-w", "p1=v1", "-e", "-w", "p2=v2"]);
        // 第二个 -w 会被移除，-e 会被移到位置参数之前
        assert_eq!(
            args,
            vec!["sysctl", "--dry-run", "-w", "-e", "p1=v1", "p2=v2"]
        );
    }

    #[test]
    fn test_parse_from_multiple_write_options() {
        use crate::types::Operation;

        // 测试多个 -w 选项能正确解析
        let config = parse_from(["sysctl", "-w", "param1=value1", "-w", "param2=value2"]).unwrap();
        match config.operation {
            Operation::Write(params) => {
                assert_eq!(params.len(), 2);
                assert_eq!(params[0], ("param1".to_string(), "value1".to_string()));
                assert_eq!(params[1], ("param2".to_string(), "value2".to_string()));
            }
            _ => panic!("Expected Write operation"),
        }
    }

    #[test]
    fn test_parse_from_three_write_options() {
        use crate::types::Operation;

        // 测试三个 -w 选项能正确解析
        let config = parse_from(["sysctl", "-w", "p1=v1", "-w", "p2=v2", "-w", "p3=v3"]).unwrap();
        match config.operation {
            Operation::Write(params) => {
                assert_eq!(params.len(), 3);
                assert_eq!(params[0], ("p1".to_string(), "v1".to_string()));
                assert_eq!(params[1], ("p2".to_string(), "v2".to_string()));
                assert_eq!(params[2], ("p3".to_string(), "v3".to_string()));
            }
            _ => panic!("Expected Write operation"),
        }
    }
}
