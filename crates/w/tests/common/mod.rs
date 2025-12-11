//! 测试公共模块
//!
//! 提供 w 兼容性测试所需的共享工具和辅助函数

use regex::Regex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Mutex;

// ============================================================================
// 对比模式和结果类型（需求 1.1, 2.1, 3.1, 4.1）
// ============================================================================

/// 对比模式枚举
///
/// 定义四种标准化的对比机制，用于兼容性测试
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareMode {
    /// 标准输出完全对比 - 逐字节比较 stdout
    StdoutExact,
    /// 标准输出过滤动态值对比 - 先过滤动态值再比较 stdout
    StdoutFiltered,
    /// 标准错误完全对比 - 逐字节比较 stderr
    StderrExact,
    /// 退出码对比 - 比较退出码
    ExitCode,
}

impl std::fmt::Display for CompareMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompareMode::StdoutExact => write!(f, "标准输出完全对比"),
            CompareMode::StdoutFiltered => write!(f, "标准输出过滤对比"),
            CompareMode::StderrExact => write!(f, "标准错误完全对比"),
            CompareMode::ExitCode => write!(f, "退出码对比"),
        }
    }
}

// ============================================================================
// 单项对比结果（需求 1.3, 2.4, 3.3, 4.3）
// ============================================================================

/// 单项对比结果
///
/// 记录单个对比模式的执行结果
#[derive(Debug, Clone)]
pub struct SingleCompareResult {
    /// 对比模式
    pub mode: CompareMode,
    /// 是否匹配
    pub matched: bool,
    /// 差异描述（如果不匹配）
    pub diff: Option<String>,
    /// 重构版本的值
    pub our_value: String,
    /// 原生版本的值
    pub system_value: String,
}

impl SingleCompareResult {
    /// 创建成功的对比结果
    pub fn success(mode: CompareMode, our_value: String, system_value: String) -> Self {
        Self {
            mode,
            matched: true,
            diff: None,
            our_value,
            system_value,
        }
    }

    /// 创建失败的对比结果
    pub fn failure(
        mode: CompareMode,
        our_value: String,
        system_value: String,
        diff: String,
    ) -> Self {
        Self {
            mode,
            matched: false,
            diff: Some(diff),
            our_value,
            system_value,
        }
    }

    /// 检查是否匹配
    pub fn is_matched(&self) -> bool {
        self.matched
    }
}

// ============================================================================
// 组合对比结果（需求 5.3, 5.4）
// ============================================================================

/// 组合对比结果
///
/// 汇总多个对比模式的执行结果
#[derive(Debug, Clone)]
pub struct CompareResult {
    /// 各项对比结果
    pub results: Vec<SingleCompareResult>,
    /// 是否全部匹配
    pub all_matched: bool,
}

impl CompareResult {
    /// 创建新的对比结果
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
            all_matched: true,
        }
    }

    /// 添加单项对比结果
    pub fn add(&mut self, result: SingleCompareResult) {
        if !result.matched {
            self.all_matched = false;
        }
        self.results.push(result);
    }

    /// 检查是否全部匹配
    pub fn is_success(&self) -> bool {
        self.all_matched
    }

    /// 获取失败的对比结果
    pub fn failures(&self) -> Vec<&SingleCompareResult> {
        self.results.iter().filter(|r| !r.matched).collect()
    }

    /// 获取指定模式的对比结果
    pub fn get_result(&self, mode: CompareMode) -> Option<&SingleCompareResult> {
        self.results.iter().find(|r| r.mode == mode)
    }

    /// 生成错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: w {}\n", args.join(" ")));
        msg.push('\n');

        for result in &self.results {
            if !result.matched {
                msg.push_str(&format!("【{}失败】\n", result.mode));
                if let Some(ref diff) = result.diff {
                    msg.push_str(&format!("  差异: {}\n", diff));
                }
                msg.push_str(&format!("  重构版本: {:?}\n", result.our_value));
                msg.push_str(&format!("  原生版本: {:?}\n", result.system_value));
                msg.push('\n');
            }
        }

        msg
    }
}

impl Default for CompareResult {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// 过滤规则系统（需求 2.1, 2.2）
// ============================================================================

/// 过滤规则
///
/// 用于过滤输出中的动态值（如时间、负载等），使对比更加稳定
#[derive(Debug, Clone)]
pub struct FilterRule {
    /// 规则名称
    pub name: String,
    /// 匹配模式（正则表达式）
    pub pattern: Regex,
    /// 替换文本
    pub replacement: String,
}

impl FilterRule {
    /// 创建新的过滤规则
    ///
    /// # 参数
    ///
    /// * `name` - 规则名称，用于调试和日志
    /// * `pattern` - 正则表达式模式
    /// * `replacement` - 替换文本
    ///
    /// # 返回值
    ///
    /// 成功返回 FilterRule，失败返回正则表达式错误
    ///
    /// # 示例
    ///
    /// ```
    /// let rule = FilterRule::new("time", r"\d{1,2}:\d{2}(:\d{2})?", "<TIME>").unwrap();
    /// ```
    pub fn new(name: &str, pattern: &str, replacement: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            name: name.to_string(),
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
        })
    }

    /// 应用过滤规则到输入字符串
    ///
    /// # 参数
    ///
    /// * `input` - 输入字符串
    ///
    /// # 返回值
    ///
    /// 返回替换后的字符串
    ///
    /// # 示例
    ///
    /// ```
    /// let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap();
    /// let result = rule.apply("Current time: 10:30:45");
    /// assert_eq!(result, "Current time: <TIME>");
    /// ```
    pub fn apply(&self, input: &str) -> String {
        self.pattern.replace_all(input, &self.replacement).to_string()
    }
}

/// 预定义的过滤规则集
pub struct FilterRules;

impl FilterRules {
    /// w 命令的过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - 当前时间 (HH:MM:SS)
    /// - 运行时间 (up X days, H:MM)
    /// - 负载平均值 (load average: X.XX, X.XX, X.XX)
    /// - 空闲时间 (IDLE 列)
    /// - CPU 时间 (JCPU, PCPU 列)
    /// - 用户数量 (X user/users)
    pub fn w_rules() -> Vec<FilterRule> {
        vec![
            // 负载平均值: load average: X.XX, X.XX, X.XX
            // 必须在时间规则之前，因为负载值可能包含小数点
            FilterRule::new(
                "load_average",
                r"load average:\s*[\d.]+,\s*[\d.]+,\s*[\d.]+",
                "load average: <LOAD>, <LOAD>, <LOAD>",
            )
            .expect("Invalid load_average pattern"),
            // 用户数量: X user 或 X users
            FilterRule::new("user_count", r"\d+\s+users?", "<N> users")
                .expect("Invalid user_count pattern"),
            // 运行时间: up X days, H:MM 或 up H:MM 或 up X day, H:MM 或 up X min
            // 必须在时间规则之前处理
            FilterRule::new(
                "uptime",
                r"up\s+(?:\d+\s+days?,\s*)?\d+:\d+|up\s+\d+\s+min",
                "up <UPTIME>",
            )
            .expect("Invalid uptime pattern"),
            // 当前时间: HH:MM:SS（标题行开头）
            FilterRule::new("header_time", r"^\s*\d{1,2}:\d{2}:\d{2}", " <TIME>")
                .expect("Invalid header_time pattern"),
            // LOGIN@ 列的时间: HH:MM 或 Day HH 或 Weekday
            // 这个模式匹配 LOGIN@ 列中的各种时间格式
            FilterRule::new(
                "login_time",
                r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)\d{2}|\d{1,2}:\d{2}|\d{1,2}[A-Za-z]{3}\d{2}",
                "<LOGIN>",
            )
            .expect("Invalid login_time pattern"),
            // CPU 时间: X.XXs（JCPU, PCPU 列）
            // 必须在 idle_time 之前，因为 idle_time 的模式可能会匹配 CPU 时间的一部分
            FilterRule::new("cpu_time", r"\d+\.\d+s", "<CPU>s")
                .expect("Invalid cpu_time pattern"),
            // IDLE 列: Xs, Xm, X:XX, Xdays 等
            // 注意：这个模式需要小心，避免匹配其他数字
            FilterRule::new(
                "idle_time",
                r"\b\d+days?\b|\b\d+:\d{2}m?\b|\b\d+[smh]\b",
                "<IDLE>",
            )
            .expect("Invalid idle_time pattern"),
        ]
    }

    /// 应用所有过滤规则到输入字符串
    ///
    /// # 参数
    ///
    /// * `rules` - 过滤规则列表
    /// * `input` - 输入字符串
    ///
    /// # 返回值
    ///
    /// 返回应用所有规则后的字符串
    pub fn apply_all(rules: &[FilterRule], input: &str) -> String {
        let mut result = input.to_string();
        for rule in rules {
            result = rule.apply(&result);
        }
        result
    }
}
// ============================================================================
// 对比器实现（需求 1.1, 1.2, 1.3, 2.1, 2.3, 2.4, 3.1, 3.2, 3.3, 4.1, 4.2, 4.3, 5.1, 5.2, 5.3, 5.4）
// ============================================================================

/// 对比器
///
/// 提供统一的对比接口，支持四种对比模式
pub struct Comparator {
    /// 过滤规则（用于 StdoutFiltered 模式）
    filter_rules: Vec<FilterRule>,
}

impl Comparator {
    /// 创建新的对比器
    ///
    /// # 参数
    ///
    /// * `filter_rules` - 过滤规则列表
    pub fn new(filter_rules: Vec<FilterRule>) -> Self {
        Self { filter_rules }
    }

    /// 创建使用 w 命令默认过滤规则的对比器
    pub fn with_w_rules() -> Self {
        Self::new(FilterRules::w_rules())
    }

    /// 标准输出完全对比（需求 1.1, 1.2, 1.3）
    ///
    /// 逐字节比较两个命令的标准输出
    pub fn compare_stdout_exact(
        &self,
        our_result: &CommandResult,
        system_result: &CommandResult,
    ) -> SingleCompareResult {
        let our_stdout = &our_result.stdout;
        let system_stdout = &system_result.stdout;

        if our_stdout == system_stdout {
            SingleCompareResult::success(
                CompareMode::StdoutExact,
                our_stdout.clone(),
                system_stdout.clone(),
            )
        } else {
            let diffs = compare_strings(our_stdout, system_stdout);
            let diff_msg = diffs.join("\n");
            SingleCompareResult::failure(
                CompareMode::StdoutExact,
                our_stdout.clone(),
                system_stdout.clone(),
                diff_msg,
            )
        }
    }

    /// 标准输出过滤对比（需求 2.1, 2.3, 2.4）
    ///
    /// 先应用过滤规则，再比较两个命令的标准输出
    pub fn compare_stdout_filtered(
        &self,
        our_result: &CommandResult,
        system_result: &CommandResult,
    ) -> SingleCompareResult {
        let our_stdout = &our_result.stdout;
        let system_stdout = &system_result.stdout;

        // 应用过滤规则
        let our_filtered = FilterRules::apply_all(&self.filter_rules, our_stdout);
        let system_filtered = FilterRules::apply_all(&self.filter_rules, system_stdout);

        if our_filtered == system_filtered {
            SingleCompareResult::success(
                CompareMode::StdoutFiltered,
                our_filtered,
                system_filtered,
            )
        } else {
            let diffs = compare_strings(&our_filtered, &system_filtered);
            let diff_msg = diffs.join("\n");
            SingleCompareResult::failure(
                CompareMode::StdoutFiltered,
                our_filtered,
                system_filtered,
                diff_msg,
            )
        }
    }

    /// 标准错误完全对比（需求 3.1, 3.2, 3.3）
    ///
    /// 逐字节比较两个命令的标准错误输出
    pub fn compare_stderr_exact(
        &self,
        our_result: &CommandResult,
        system_result: &CommandResult,
    ) -> SingleCompareResult {
        let our_stderr = &our_result.stderr;
        let system_stderr = &system_result.stderr;

        if our_stderr == system_stderr {
            SingleCompareResult::success(
                CompareMode::StderrExact,
                our_stderr.clone(),
                system_stderr.clone(),
            )
        } else {
            let diffs = compare_strings(our_stderr, system_stderr);
            let diff_msg = diffs.join("\n");
            SingleCompareResult::failure(
                CompareMode::StderrExact,
                our_stderr.clone(),
                system_stderr.clone(),
                diff_msg,
            )
        }
    }

    /// 退出码对比（需求 4.1, 4.2, 4.3）
    ///
    /// 比较两个命令的退出码
    pub fn compare_exit_code(
        &self,
        our_result: &CommandResult,
        system_result: &CommandResult,
    ) -> SingleCompareResult {
        let our_code = our_result.exit_code;
        let system_code = system_result.exit_code;

        if our_code == system_code {
            SingleCompareResult::success(
                CompareMode::ExitCode,
                our_code.to_string(),
                system_code.to_string(),
            )
        } else {
            let diff_msg = format!("退出码不同: {} vs {}", our_code, system_code);
            SingleCompareResult::failure(
                CompareMode::ExitCode,
                our_code.to_string(),
                system_code.to_string(),
                diff_msg,
            )
        }
    }

    /// 组合对比（需求 5.1, 5.2, 5.3, 5.4）
    ///
    /// 根据指定的对比模式列表执行多项对比
    ///
    /// # 参数
    ///
    /// * `our_result` - 重构版本的命令执行结果
    /// * `system_result` - 原生版本的命令执行结果
    /// * `modes` - 要执行的对比模式列表
    ///
    /// # 返回值
    ///
    /// 返回包含所有对比结果的 CompareResult
    pub fn compare(
        &self,
        our_result: &CommandResult,
        system_result: &CommandResult,
        modes: &[CompareMode],
    ) -> CompareResult {
        let mut result = CompareResult::new();

        for mode in modes {
            let single_result = match mode {
                CompareMode::StdoutExact => self.compare_stdout_exact(our_result, system_result),
                CompareMode::StdoutFiltered => {
                    self.compare_stdout_filtered(our_result, system_result)
                }
                CompareMode::StderrExact => self.compare_stderr_exact(our_result, system_result),
                CompareMode::ExitCode => self.compare_exit_code(our_result, system_result),
            };
            result.add(single_result);
        }

        result
    }
}

impl Default for Comparator {
    fn default() -> Self {
        Self::with_w_rules()
    }
}


/// 日志配置
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// 日志根目录
    pub log_dir: PathBuf,
    /// 工具名称（用于子目录）
    pub tool_name: String,
    /// 最大保留日志文件数量
    pub max_log_files: usize,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            log_dir: PathBuf::from("target/test-logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        }
    }
}

impl LogConfig {
    /// 创建新的日志配置
    pub fn new(tool_name: &str) -> Self {
        Self {
            tool_name: tool_name.to_string(),
            ..Default::default()
        }
    }

    /// 获取工具的日志目录路径
    pub fn tool_log_dir(&self) -> PathBuf {
        self.log_dir.join(&self.tool_name)
    }

    /// 创建日志目录（如果不存在）
    pub fn ensure_log_dir(&self) -> std::io::Result<()> {
        fs::create_dir_all(self.tool_log_dir())
    }


    /// 生成带时间戳的日志文件名
    pub fn generate_log_filename(&self) -> String {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("{}_compat_test_{}.log", self.tool_name, timestamp)
    }

    /// 获取日志文件完整路径
    pub fn log_file_path(&self) -> PathBuf {
        self.tool_log_dir().join(self.generate_log_filename())
    }

    /// 清理旧日志文件，保留最新的 max_log_files 个
    pub fn cleanup_old_logs(&self) -> std::io::Result<()> {
        let log_dir = self.tool_log_dir();
        if !log_dir.exists() {
            return Ok(());
        }

        let mut log_files: Vec<_> = fs::read_dir(&log_dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "log"))
            .collect();

        if log_files.len() <= self.max_log_files {
            return Ok(());
        }

        log_files.sort_by(|a, b| {
            let time_a = a.metadata().and_then(|m| m.modified()).ok();
            let time_b = b.metadata().and_then(|m| m.modified()).ok();
            time_b.cmp(&time_a)
        });

        for entry in log_files.iter().skip(self.max_log_files) {
            let _ = fs::remove_file(entry.path());
        }

        Ok(())
    }
}

/// 日志管理器
pub struct LogManager {
    config: LogConfig,
    file: Option<File>,
}

impl LogManager {
    /// 创建新的日志管理器
    pub fn new(config: LogConfig) -> Self {
        Self { config, file: None }
    }

    /// 初始化日志文件
    pub fn init(&mut self) -> std::io::Result<()> {
        self.config.ensure_log_dir()?;
        self.config.cleanup_old_logs()?;

        let log_path = self.config.log_file_path();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;

        self.file = Some(file);
        self.write_header(&log_path)?;

        eprintln!("兼容性测试日志文件: {}", log_path.display());

        Ok(())
    }

    /// 写入日志头
    fn write_header(&mut self, log_path: &PathBuf) -> std::io::Result<()> {
        if let Some(ref mut file) = self.file {
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            writeln!(file, "{}", "=".repeat(80))?;
            writeln!(file, "{} 兼容性测试日志", self.config.tool_name)?;
            writeln!(file, "时间戳: {}", timestamp)?;
            writeln!(file, "日志文件: {}", log_path.display())?;
            writeln!(
                file,
                "工作目录: {}",
                std::env::current_dir().unwrap().display()
            )?;
            writeln!(file, "{}", "=".repeat(80))?;
            writeln!(file)?;
            file.flush()?;
        }
        Ok(())
    }

    /// 获取日志文件句柄的克隆
    pub fn get_file(&self) -> std::io::Result<File> {
        self.file
            .as_ref()
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "Log file not initialized")
            })?
            .try_clone()
    }
}

/// 全局日志管理器
static LOG_MANAGER: Mutex<Option<LogManager>> = Mutex::new(None);

/// 获取或创建日志文件
fn get_log_file() -> std::io::Result<File> {
    let mut manager = LOG_MANAGER.lock().unwrap();

    if manager.is_none() {
        let project_root = std::env::var("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut current = std::env::current_dir().unwrap();
                while !current.join("Cargo.toml").exists() && current.parent().is_some() {
                    current = current.parent().unwrap().to_path_buf();
                }
                current
            });

        let config = LogConfig {
            log_dir: project_root.join("target").join("test-logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        };

        let mut log_manager = LogManager::new(config);
        log_manager.init()?;
        *manager = Some(log_manager);
    }

    manager.as_ref().unwrap().get_file()
}


/// 命令执行结果
#[derive(Debug, Clone)]
pub struct CommandResult {
    /// 标准输出
    pub stdout: String,
    /// 标准错误输出
    pub stderr: String,
    /// 退出码
    pub exit_code: i32,
}

impl CommandResult {
    /// 从 Output 创建 CommandResult
    pub fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }

    /// 检查命令是否成功
    pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// 检查命令是否失败
    pub fn is_failure(&self) -> bool {
        self.exit_code != 0
    }

    /// 获取合并的输出（stdout + stderr）
    #[allow(dead_code)]
    pub fn combined_output(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

/// 运行 w 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
#[allow(dead_code)]
pub fn run_w_command(args: &[&str]) -> CommandResult {
    let w_bin = std::env::var("CARGO_BIN_EXE_w").unwrap_or_else(|_| {
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop();
        if path.ends_with("deps") {
            path.pop();
        }
        path.push("w");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&w_bin)
        .args(args)
        .output()
        .expect("Failed to execute w command");

    CommandResult::from_output(output)
}

/// 运行系统原生 w 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 w 命令则返回 None
#[allow(dead_code)]
pub fn run_system_w_command(args: &[&str]) -> Option<CommandResult> {
    let w_paths = [
        "/usr/bin/w",
        "/bin/w",
        "w",
    ];

    for w_path in &w_paths {
        if let Ok(output) = Command::new(w_path)
            .args(args)
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .output()
        {
            return Some(CommandResult::from_output(output));
        }
    }

    None
}

/// 检查是否有系统 w 命令可用
///
/// # 返回值
///
/// 如果系统有 w 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_w() -> bool {
    let w_paths = ["/usr/bin/w", "/bin/w"];

    for w_path in &w_paths {
        if Command::new(w_path)
            .arg("--version")
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .output()
            .is_ok()
        {
            return true;
        }
    }

    false
}


/// 比较两个字符串的差异
#[allow(dead_code)]
pub fn compare_strings(s1: &str, s2: &str) -> Vec<String> {
    let mut differences = Vec::new();

    if s1.len() != s2.len() {
        differences.push(format!("长度不同: {} vs {}", s1.len(), s2.len()));
    }

    let lines1: Vec<&str> = s1.lines().collect();
    let lines2: Vec<&str> = s2.lines().collect();

    if lines1.len() != lines2.len() {
        differences.push(format!("行数不同: {} vs {}", lines1.len(), lines2.len()));
    }

    let max_lines = lines1.len().max(lines2.len());
    for i in 0..max_lines {
        let line1 = lines1.get(i).unwrap_or(&"");
        let line2 = lines2.get(i).unwrap_or(&"");

        if line1 != line2 {
            differences.push(format!("第 {} 行不同:", i + 1));
            differences.push(format!("  重构版本: {:?}", line1));
            differences.push(format!("  原生版本: {:?}", line2));

            if line1.len() != line2.len() {
                differences.push(format!("  长度: {} vs {}", line1.len(), line2.len()));
            }
        }
    }

    differences
}

/// 记录测试命令和结果
#[allow(dead_code)]
pub fn log_test_comparison(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    if let Ok(mut file) = get_log_file() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let _ = writeln!(file, "--- 测试: {} ---", test_name);
        let _ = writeln!(file, "时间戳: {}", timestamp);
        let _ = writeln!(file);

        let _ = writeln!(file, "命令参数: w {}", args.join(" "));
        let _ = writeln!(file);

        let _ = writeln!(file, "【重构版本】");
        let _ = writeln!(file, "退出码: {}", our_result.exit_code);
        if !our_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                our_result.stdout.len(),
                our_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !our_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                our_result.stderr.len(),
                our_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        let _ = writeln!(file, "【原生版本】");
        let _ = writeln!(file, "退出码: {}", system_result.exit_code);
        if !system_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                system_result.stdout.len(),
                system_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !system_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                system_result.stderr.len(),
                system_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        let _ = writeln!(file, "【比较结果】");
        let exit_code_match = our_result.exit_code == system_result.exit_code;
        let _ = writeln!(
            file,
            "退出码匹配: {}",
            if exit_code_match { "✓" } else { "✗" }
        );

        let stdout_match = our_result.stdout == system_result.stdout;
        let _ = writeln!(
            file,
            "标准输出匹配: {}",
            if stdout_match { "✓" } else { "✗" }
        );
        if !stdout_match {
            let _ = writeln!(file, "标准输出差异:");
            let diffs = compare_strings(&our_result.stdout, &system_result.stdout);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
        }

        let stderr_match = our_result.stderr == system_result.stderr;
        let _ = writeln!(
            file,
            "标准错误匹配: {}",
            if stderr_match { "✓" } else { "✗" }
        );
        if !stderr_match {
            let _ = writeln!(file, "标准错误差异:");
            let diffs = compare_strings(&our_result.stderr, &system_result.stderr);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
        }

        let _ = writeln!(file, "{}", "=".repeat(80));
        let _ = writeln!(file);

        let _ = file.flush();
    }
}

// ============================================================================
// 日志记录增强（需求 1.4, 2.5, 3.4, 4.4）
// ============================================================================

/// 记录 CompareResult 对比结果（需求 1.4, 3.4, 4.4）
///
/// 使用新的对比框架记录测试结果，支持多种对比模式
#[allow(dead_code)]
fn log_compare_result(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    compare_result: &CompareResult,
) {
    if let Ok(mut file) = get_log_file() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let _ = writeln!(file, "--- 测试: {} ---", test_name);
        let _ = writeln!(file, "时间戳: {}", timestamp);
        let _ = writeln!(file);

        let _ = writeln!(file, "命令参数: w {}", args.join(" "));
        let _ = writeln!(file);

        // 记录重构版本输出
        let _ = writeln!(file, "【重构版本】");
        let _ = writeln!(file, "退出码: {}", our_result.exit_code);
        if !our_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                our_result.stdout.len(),
                our_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !our_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                our_result.stderr.len(),
                our_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        // 记录原生版本输出
        let _ = writeln!(file, "【原生版本】");
        let _ = writeln!(file, "退出码: {}", system_result.exit_code);
        if !system_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                system_result.stdout.len(),
                system_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !system_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                system_result.stderr.len(),
                system_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        // 记录对比结果
        let _ = writeln!(file, "【对比结果】");
        let _ = writeln!(
            file,
            "总体结果: {}",
            if compare_result.is_success() {
                "✓ 通过"
            } else {
                "✗ 失败"
            }
        );
        let _ = writeln!(file, "对比模式数量: {}", compare_result.results.len());
        let _ = writeln!(file);

        // 记录每个对比模式的结果
        for single_result in &compare_result.results {
            let status = if single_result.is_matched() {
                "✓"
            } else {
                "✗"
            };
            let _ = writeln!(file, "{} {}", status, single_result.mode);

            if !single_result.is_matched() {
                if let Some(ref diff) = single_result.diff {
                    let _ = writeln!(file, "  差异: {}", diff);
                }
                let _ = writeln!(file, "  重构版本值: {:?}", single_result.our_value);
                let _ = writeln!(file, "  原生版本值: {:?}", single_result.system_value);
            }
            let _ = writeln!(file);
        }

        let _ = writeln!(file, "{}", "=".repeat(80));
        let _ = writeln!(file);

        let _ = file.flush();
    }
}

/// 记录过滤前后的输出（需求 2.5）
///
/// 用于调试过滤规则，记录应用过滤规则前后的输出变化
#[allow(dead_code)]
fn log_filtered_output(
    test_name: &str,
    label: &str,
    original: &str,
    filtered: &str,
    rules: &[FilterRule],
) {
    if let Ok(mut file) = get_log_file() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let _ = writeln!(file, "--- 过滤输出记录: {} - {} ---", test_name, label);
        let _ = writeln!(file, "时间戳: {}", timestamp);
        let _ = writeln!(file);

        let _ = writeln!(file, "【应用的过滤规则】");
        for rule in rules {
            let _ = writeln!(file, "  - {}: {} -> {}", rule.name, rule.pattern, rule.replacement);
        }
        let _ = writeln!(file);

        let _ = writeln!(file, "【原始输出】");
        let _ = writeln!(file, "{} 字节, {} 行", original.len(), original.lines().count());
        let _ = writeln!(file, "{}", original);
        let _ = writeln!(file);

        let _ = writeln!(file, "【过滤后输出】");
        let _ = writeln!(file, "{} 字节, {} 行", filtered.len(), filtered.lines().count());
        let _ = writeln!(file, "{}", filtered);
        let _ = writeln!(file);

        // 显示差异
        if original != filtered {
            let _ = writeln!(file, "【变化详情】");
            let diffs = compare_strings(original, filtered);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
            let _ = writeln!(file);
        } else {
            let _ = writeln!(file, "【无变化】");
            let _ = writeln!(file);
        }

        let _ = writeln!(file, "{}", "=".repeat(80));
        let _ = writeln!(file);

        let _ = file.flush();
    }
}

/// 记录对比结果并在失败时记录过滤输出（组合函数）
///
/// 这是一个便捷函数，结合了 log_compare_result 和 log_filtered_output
#[allow(dead_code)]
fn log_comparison_with_filter_details(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    compare_result: &CompareResult,
    filter_rules: &[FilterRule],
) {
    // 首先记录基本对比结果
    log_compare_result(test_name, args, our_result, system_result, compare_result);

    // 如果使用了过滤对比且失败，记录过滤详情
    if let Some(filtered_result) = compare_result.get_result(CompareMode::StdoutFiltered) {
        if !filtered_result.is_matched() {
            // 应用过滤规则
            let our_filtered = FilterRules::apply_all(filter_rules, &our_result.stdout);
            let system_filtered = FilterRules::apply_all(filter_rules, &system_result.stdout);

            // 记录重构版本的过滤详情
            log_filtered_output(
                test_name,
                "重构版本",
                &our_result.stdout,
                &our_filtered,
                filter_rules,
            );

            // 记录原生版本的过滤详情
            log_filtered_output(
                test_name,
                "原生版本",
                &system_result.stdout,
                &system_filtered,
                filter_rules,
            );
        }
    }
}

// ============================================================================
// 断言函数重构（需求 5.4, 6.2）
// ============================================================================

/// 通用对比断言函数（需求 5.4）
///
/// 使用 CompareResult 进行断言，支持多种对比模式的组合
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令参数
/// * `our_result` - 重构版本的命令执行结果
/// * `system_result` - 原生版本的命令执行结果
/// * `compare_result` - 对比结果
///
/// # Panics
///
/// 如果对比失败，会 panic 并显示详细的错误信息
#[track_caller]
#[allow(dead_code)]
fn assert_compare_success(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    compare_result: &CompareResult,
) {
    // 记录对比结果到日志
    log_compare_result(test_name, args, our_result, system_result, compare_result);

    // 如果对比失败，生成错误消息并 panic
    if !compare_result.is_success() {
        let error_msg = compare_result.error_message(test_name, args);
        panic!("{}", error_msg);
    }
}

/// 通用对比断言函数（带过滤详情）
///
/// 类似 assert_compare_success，但在失败时会额外记录过滤详情
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令参数
/// * `our_result` - 重构版本的命令执行结果
/// * `system_result` - 原生版本的命令执行结果
/// * `compare_result` - 对比结果
/// * `filter_rules` - 过滤规则（用于记录过滤详情）
///
/// # Panics
///
/// 如果对比失败，会 panic 并显示详细的错误信息
#[track_caller]
#[allow(dead_code)]
fn assert_compare_success_with_filter_details(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    compare_result: &CompareResult,
    filter_rules: &[FilterRule],
) {
    // 记录对比结果和过滤详情到日志
    log_comparison_with_filter_details(
        test_name,
        args,
        our_result,
        system_result,
        compare_result,
        filter_rules,
    );

    // 如果对比失败，生成错误消息并 panic
    if !compare_result.is_success() {
        let error_msg = compare_result.error_message(test_name, args);
        panic!("{}", error_msg);
    }
}

/// 使用 Comparator 执行对比并断言（便捷函数）
///
/// 这是一个高级便捷函数，封装了对比和断言的完整流程
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令参数
/// * `our_result` - 重构版本的命令执行结果
/// * `system_result` - 原生版本的命令执行结果
/// * `modes` - 要执行的对比模式列表
///
/// # Panics
///
/// 如果对比失败，会 panic 并显示详细的错误信息
///
/// # 示例
///
/// ```no_run
/// use crate::common::*;
///
/// let our_result = run_w_command(&["-h"]);
/// let system_result = run_system_w_command(&["-h"]).unwrap();
///
/// assert_compat(
///     "test_help",
///     &["-h"],
///     &our_result,
///     &system_result,
///     &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
/// );
/// ```
#[track_caller]
#[allow(dead_code)]
fn assert_compat(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    modes: &[CompareMode],
) {
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(our_result, system_result, modes);
    assert_compare_success_with_filter_details(
        test_name,
        args,
        our_result,
        system_result,
        &compare_result,
        &comparator.filter_rules,
    );
}

/// 使用自定义 Comparator 执行对比并断言
///
/// 类似 assert_compat，但允许使用自定义的 Comparator
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令参数
/// * `our_result` - 重构版本的命令执行结果
/// * `system_result` - 原生版本的命令执行结果
/// * `comparator` - 自定义的 Comparator
/// * `modes` - 要执行的对比模式列表
///
/// # Panics
///
/// 如果对比失败，会 panic 并显示详细的错误信息
#[track_caller]
#[allow(dead_code)]
fn assert_compat_with_comparator(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    comparator: &Comparator,
    modes: &[CompareMode],
) {
    let compare_result = comparator.compare(our_result, system_result, modes);
    assert_compare_success_with_filter_details(
        test_name,
        args,
        our_result,
        system_result,
        &compare_result,
        &comparator.filter_rules,
    );
}

// ============================================================================
// 向后兼容的断言函数（需求 6.2）
// ============================================================================
//
// 注意：以下函数保持不变，以确保现有测试代码继续工作
// 它们使用旧的 log_test_comparison 和 compare_results 函数
//
// 已有的向后兼容函数：
// - assert_results_compatible_with_log
// - assert_results_compatible_stdout_only_with_log
// - assert_exit_code_compatible_with_log
//
// 这些函数继续使用旧的 CompatibilityResult 类型，确保现有测试不受影响


/// 断言输出包含指定字符串
#[track_caller]
#[allow(dead_code)]
pub fn assert_output_contains(output: &str, expected: &str, message: &str) {
    assert!(
        output.contains(expected),
        "{message}\nExpected output to contain: '{expected}'\nActual output: '{output}'"
    );
}

/// 断言输出不包含指定字符串
#[track_caller]
#[allow(dead_code)]
pub fn assert_output_not_contains(output: &str, unexpected: &str, message: &str) {
    assert!(
        !output.contains(unexpected),
        "{message}\nExpected output NOT to contain: '{unexpected}'\nActual output: '{output}'"
    );
}

/// 断言退出码
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code(actual: i32, expected: i32, message: &str) {
    assert_eq!(
        actual, expected,
        "{message}\nExpected exit code: {expected}\nActual exit code: {actual}"
    );
}

/// 断言命令成功
#[track_caller]
#[allow(dead_code)]
pub fn assert_success(result: &CommandResult, message: &str) {
    assert!(
        result.is_success(),
        "{}\nCommand failed with exit code: {}\nStderr: {}",
        message,
        result.exit_code,
        result.stderr
    );
}

/// 断言命令失败
#[track_caller]
#[allow(dead_code)]
pub fn assert_failure(result: &CommandResult, message: &str) {
    assert!(
        result.is_failure(),
        "{}\nCommand succeeded unexpectedly\nStdout: {}",
        message,
        result.stdout
    );
}

/// 兼容性比较结果
#[derive(Debug)]
pub struct CompatibilityResult {
    /// 退出码是否匹配
    pub exit_code_match: bool,
    /// 标准输出是否匹配
    pub stdout_match: bool,
    /// 标准错误是否匹配
    pub stderr_match: bool,
    /// 退出码差异描述
    pub exit_code_diff: Option<String>,
    /// 标准输出差异列表
    pub stdout_diffs: Vec<String>,
    /// 标准错误差异列表
    pub stderr_diffs: Vec<String>,
}

impl CompatibilityResult {
    /// 检查是否完全兼容
    pub fn is_compatible(&self) -> bool {
        self.exit_code_match && self.stdout_match && self.stderr_match
    }

    /// 生成详细的错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: w {}\n", args.join(" ")));
        msg.push('\n');

        if !self.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = self.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !self.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &self.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !self.stderr_match {
            msg.push_str("【标准错误不匹配】\n");
            for diff in &self.stderr_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        msg
    }
}

/// 比较两个命令结果的兼容性
#[allow(dead_code)]
pub fn compare_results(
    our_result: &CommandResult,
    system_result: &CommandResult,
) -> CompatibilityResult {
    let exit_code_match = our_result.exit_code == system_result.exit_code;
    let exit_code_diff = if !exit_code_match {
        Some(format!(
            "重构版本: {}, 原生版本: {}",
            our_result.exit_code, system_result.exit_code
        ))
    } else {
        None
    };

    let stdout_match = our_result.stdout == system_result.stdout;
    let stdout_diffs = if !stdout_match {
        compare_strings(&our_result.stdout, &system_result.stdout)
    } else {
        Vec::new()
    };

    let stderr_match = our_result.stderr == system_result.stderr;
    let stderr_diffs = if !stderr_match {
        compare_strings(&our_result.stderr, &system_result.stderr)
    } else {
        Vec::new()
    };

    CompatibilityResult {
        exit_code_match,
        stdout_match,
        stderr_match,
        exit_code_diff,
        stdout_diffs,
        stderr_diffs,
    }
}


/// 断言两个命令结果兼容，并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    let compat_result = compare_results(our_result, system_result);

    if !compat_result.is_compatible() {
        let error_msg = compat_result.error_message(test_name, args);
        panic!("{}", error_msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码和 stdout），并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_stdout_only_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    let compat_result = compare_results(our_result, system_result);

    if !compat_result.exit_code_match || !compat_result.stdout_match {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: w {}\n", args.join(" ")));
        msg.push('\n');

        if !compat_result.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = compat_result.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !compat_result.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &compat_result.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        panic!("{}", msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码），并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    if our_result.exit_code != system_result.exit_code {
        panic!(
            "兼容性测试失败: {}\n\
             命令参数: w {}\n\n\
             【退出码不匹配】\n\
             重构版本: {}\n\
             原生版本: {}\n",
            test_name,
            args.join(" "),
            our_result.exit_code,
            system_result.exit_code
        );
    }
}

/// 比较输出格式（忽略动态内容如时间、负载等）
///
/// 用于 w 命令的输出比较，因为某些字段（如当前时间、负载、空闲时间）
/// 在两次执行之间会有变化
#[allow(dead_code)]
pub fn compare_output_format(our_output: &str, system_output: &str) -> bool {
    let our_lines: Vec<&str> = our_output.lines().collect();
    let system_lines: Vec<&str> = system_output.lines().collect();

    // 行数应该相同
    if our_lines.len() != system_lines.len() {
        return false;
    }

    // 跳过第一行（标题行，包含动态时间和负载信息）
    // 比较列标题行和会话行的格式
    for (i, (our_line, system_line)) in our_lines.iter().zip(system_lines.iter()).enumerate() {
        if i == 0 {
            // 标题行：只检查是否包含关键字
            let has_up = our_line.contains("up") && system_line.contains("up");
            let has_users = (our_line.contains("user") || our_line.contains("users"))
                && (system_line.contains("user") || system_line.contains("users"));
            let has_load = our_line.contains("load average") && system_line.contains("load average");
            if !(has_up && has_users && has_load) {
                return false;
            }
        } else if i == 1 {
            // 列标题行：应该完全匹配（或至少包含相同的列名）
            let our_cols: Vec<&str> = our_line.split_whitespace().collect();
            let system_cols: Vec<&str> = system_line.split_whitespace().collect();
            if our_cols != system_cols {
                return false;
            }
        } else {
            // 会话行：比较列数
            let our_cols: Vec<&str> = our_line.split_whitespace().collect();
            let system_cols: Vec<&str> = system_line.split_whitespace().collect();
            if our_cols.len() != system_cols.len() {
                return false;
            }
        }
    }

    true
}

/// 提取输出中的列标题
#[allow(dead_code)]
pub fn extract_column_headers(output: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() < 2 {
        return None;
    }

    // 列标题通常在第二行（第一行是系统信息标题）
    let header_line = lines[1];
    let headers: Vec<String> = header_line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if headers.is_empty() {
        None
    } else {
        Some(headers)
    }
}

/// 提取输出中的用户会话数
///
/// 注意：当 has_header=false 时，输出不包含任何标题行（包括列标题行），
/// 直接输出会话数据。这与系统 w -h 的行为一致。
#[allow(dead_code)]
pub fn count_sessions(output: &str, has_header: bool) -> usize {
    let lines: Vec<&str> = output.lines().collect();
    // 当 has_header=true 时，跳过系统信息行和列标题行（共 2 行）
    // 当 has_header=false 时，不跳过任何行（直接是会话数据）
    let skip_count = if has_header { 2 } else { 0 };

    if lines.len() > skip_count {
        lines.len() - skip_count
    } else {
        0
    }
}

/// 兼容性测试宏
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_w() {
                eprintln!("跳过兼容性测试：系统没有 w 命令");
                return;
            }
            $test_fn();
        }
    };
}

/// 基础测试宏
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_result_is_success() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        assert!(result.is_success());
        assert!(!result.is_failure());
    }

    #[test]
    fn test_command_result_is_failure() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };
        assert!(!result.is_success());
        assert!(result.is_failure());
    }

    #[test]
    fn test_command_result_combined_output() {
        let result = CommandResult {
            stdout: "stdout content\n".to_string(),
            stderr: "stderr content\n".to_string(),
            exit_code: 0,
        };
        assert_eq!(result.combined_output(), "stdout content\nstderr content\n");
    }

    #[test]
    fn test_compare_strings_identical() {
        let diffs = compare_strings("hello\nworld", "hello\nworld");
        assert!(diffs.is_empty());
    }

    #[test]
    fn test_compare_strings_different_lines() {
        let diffs = compare_strings("hello\nworld", "hello\nearth");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("第 2 行不同")));
    }

    #[test]
    fn test_compare_strings_different_line_count() {
        let diffs = compare_strings("hello\nworld", "hello");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("行数不同")));
    }

    #[test]
    fn test_compatibility_result_is_compatible() {
        let result = CompatibilityResult {
            exit_code_match: true,
            stdout_match: true,
            stderr_match: true,
            exit_code_diff: None,
            stdout_diffs: Vec::new(),
            stderr_diffs: Vec::new(),
        };
        assert!(result.is_compatible());
    }

    #[test]
    fn test_compatibility_result_not_compatible() {
        let result = CompatibilityResult {
            exit_code_match: false,
            stdout_match: true,
            stderr_match: true,
            exit_code_diff: Some("0 vs 1".to_string()),
            stdout_diffs: Vec::new(),
            stderr_diffs: Vec::new(),
        };
        assert!(!result.is_compatible());
    }

    #[test]
    fn test_extract_column_headers() {
        let output = " 10:00:00 up 1 day, 2:30, 1 user, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      testuser pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        let headers = extract_column_headers(output);
        assert!(headers.is_some());
        let headers = headers.unwrap();
        assert!(headers.contains(&"USER".to_string()));
        assert!(headers.contains(&"TTY".to_string()));
        assert!(headers.contains(&"WHAT".to_string()));
    }

    #[test]
    fn test_count_sessions() {
        let output = " 10:00:00 up 1 day, 2:30, 2 users, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash\n\
                      user2    pts/1    192.168.1.2      09:30    0:30   0.20s  0.10s vim";
        assert_eq!(count_sessions(output, true), 2);
    }

    #[test]
    fn test_count_sessions_no_header() {
        // 当 has_header=false 时，输出不包含任何标题行（包括列标题行），
        // 直接输出会话数据。这与系统 w -h 的行为一致。
        let output = "user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        assert_eq!(count_sessions(output, false), 1);
    }

    #[test]
    fn test_log_config_default() {
        let config = LogConfig::default();
        assert_eq!(config.tool_name, "w");
        assert_eq!(config.max_log_files, 10);
    }

    #[test]
    fn test_log_config_tool_log_dir() {
        let config = LogConfig {
            log_dir: PathBuf::from("/tmp/logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        };
        assert_eq!(config.tool_log_dir(), PathBuf::from("/tmp/logs/w"));
    }

    // ========================================================================
    // CompareMode 测试
    // ========================================================================

    #[test]
    fn test_compare_mode_display() {
        assert_eq!(format!("{}", CompareMode::StdoutExact), "标准输出完全对比");
        assert_eq!(format!("{}", CompareMode::StdoutFiltered), "标准输出过滤对比");
        assert_eq!(format!("{}", CompareMode::StderrExact), "标准错误完全对比");
        assert_eq!(format!("{}", CompareMode::ExitCode), "退出码对比");
    }

    #[test]
    fn test_compare_mode_equality() {
        assert_eq!(CompareMode::StdoutExact, CompareMode::StdoutExact);
        assert_ne!(CompareMode::StdoutExact, CompareMode::StdoutFiltered);
        assert_ne!(CompareMode::StderrExact, CompareMode::ExitCode);
    }

    #[test]
    fn test_compare_mode_clone() {
        let mode = CompareMode::StdoutFiltered;
        let cloned = mode;
        assert_eq!(mode, cloned);
    }

    // ========================================================================
    // SingleCompareResult 测试
    // ========================================================================

    #[test]
    fn test_single_compare_result_success() {
        let result = SingleCompareResult::success(
            CompareMode::StdoutExact,
            "hello".to_string(),
            "hello".to_string(),
        );
        assert!(result.is_matched());
        assert!(result.diff.is_none());
        assert_eq!(result.mode, CompareMode::StdoutExact);
        assert_eq!(result.our_value, "hello");
        assert_eq!(result.system_value, "hello");
    }

    #[test]
    fn test_single_compare_result_failure() {
        let result = SingleCompareResult::failure(
            CompareMode::ExitCode,
            "0".to_string(),
            "1".to_string(),
            "退出码不同: 0 vs 1".to_string(),
        );
        assert!(!result.is_matched());
        assert!(result.diff.is_some());
        assert_eq!(result.diff.as_ref().unwrap(), "退出码不同: 0 vs 1");
        assert_eq!(result.mode, CompareMode::ExitCode);
    }

    // ========================================================================
    // CompareResult 测试
    // ========================================================================

    #[test]
    fn test_compare_result_new() {
        let result = CompareResult::new();
        assert!(result.is_success());
        assert!(result.results.is_empty());
    }

    #[test]
    fn test_compare_result_default() {
        let result = CompareResult::default();
        assert!(result.is_success());
        assert!(result.results.is_empty());
    }

    #[test]
    fn test_compare_result_add_success() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::success(
            CompareMode::ExitCode,
            "0".to_string(),
            "0".to_string(),
        ));
        assert!(result.is_success());
        assert_eq!(result.results.len(), 1);
    }

    #[test]
    fn test_compare_result_add_failure() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::failure(
            CompareMode::StdoutExact,
            "hello".to_string(),
            "world".to_string(),
            "内容不同".to_string(),
        ));
        assert!(!result.is_success());
        assert_eq!(result.results.len(), 1);
    }

    #[test]
    fn test_compare_result_mixed() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::success(
            CompareMode::ExitCode,
            "0".to_string(),
            "0".to_string(),
        ));
        result.add(SingleCompareResult::failure(
            CompareMode::StdoutExact,
            "hello".to_string(),
            "world".to_string(),
            "内容不同".to_string(),
        ));
        assert!(!result.is_success());
        assert_eq!(result.results.len(), 2);
        assert_eq!(result.failures().len(), 1);
    }

    #[test]
    fn test_compare_result_get_result() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::success(
            CompareMode::ExitCode,
            "0".to_string(),
            "0".to_string(),
        ));
        result.add(SingleCompareResult::success(
            CompareMode::StdoutExact,
            "hello".to_string(),
            "hello".to_string(),
        ));

        let exit_result = result.get_result(CompareMode::ExitCode);
        assert!(exit_result.is_some());
        assert_eq!(exit_result.unwrap().mode, CompareMode::ExitCode);

        let stderr_result = result.get_result(CompareMode::StderrExact);
        assert!(stderr_result.is_none());
    }

    #[test]
    fn test_compare_result_error_message() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::failure(
            CompareMode::ExitCode,
            "0".to_string(),
            "1".to_string(),
            "退出码不同".to_string(),
        ));

        let msg = result.error_message("test_example", &["-s"]);
        assert!(msg.contains("兼容性测试失败: test_example"));
        assert!(msg.contains("w -s"));
        assert!(msg.contains("退出码对比失败"));
        assert!(msg.contains("退出码不同"));
    }

    // ========================================================================
    // FilterRule 测试
    // ========================================================================

    #[test]
    fn test_filter_rule_new_valid() {
        let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>");
        assert!(rule.is_ok());
        let rule = rule.unwrap();
        assert_eq!(rule.name, "time");
        assert_eq!(rule.replacement, "<TIME>");
    }

    #[test]
    fn test_filter_rule_new_invalid_pattern() {
        let rule = FilterRule::new("invalid", r"[invalid", "<INVALID>");
        assert!(rule.is_err());
    }

    #[test]
    fn test_filter_rule_apply_simple() {
        let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap();
        let result = rule.apply("Current time: 10:30:45");
        assert_eq!(result, "Current time: <TIME>");
    }

    #[test]
    fn test_filter_rule_apply_multiple_matches() {
        let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap();
        let result = rule.apply("Start: 10:30:45, End: 11:45:00");
        assert_eq!(result, "Start: <TIME>, End: <TIME>");
    }

    #[test]
    fn test_filter_rule_apply_no_match() {
        let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap();
        let result = rule.apply("No time here");
        assert_eq!(result, "No time here");
    }

    #[test]
    fn test_filter_rule_apply_empty_input() {
        let rule = FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap();
        let result = rule.apply("");
        assert_eq!(result, "");
    }

    // ========================================================================
    // FilterRules 测试
    // ========================================================================

    #[test]
    fn test_filter_rules_w_rules_not_empty() {
        let rules = FilterRules::w_rules();
        assert!(!rules.is_empty());
    }

    #[test]
    fn test_filter_rules_w_rules_contains_expected() {
        let rules = FilterRules::w_rules();
        let rule_names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert!(rule_names.contains(&"load_average"));
        assert!(rule_names.contains(&"uptime"));
        assert!(rule_names.contains(&"cpu_time"));
    }

    #[test]
    fn test_filter_rules_apply_all_load_average() {
        let rules = FilterRules::w_rules();
        let input = "load average: 0.15, 0.10, 0.05";
        let result = FilterRules::apply_all(&rules, input);
        assert_eq!(result, "load average: <LOAD>, <LOAD>, <LOAD>");
    }

    #[test]
    fn test_filter_rules_apply_all_uptime() {
        let rules = FilterRules::w_rules();
        let input = "up 1 day, 2:30";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.contains("<UPTIME>"));
    }

    #[test]
    fn test_filter_rules_apply_all_cpu_time() {
        let rules = FilterRules::w_rules();
        let input = "0.10s  0.05s";
        let result = FilterRules::apply_all(&rules, input);
        assert_eq!(result, "<CPU>s  <CPU>s");
    }

    #[test]
    fn test_filter_rules_apply_all_header_time() {
        let rules = FilterRules::w_rules();
        let input = " 10:30:45 up 1 day";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.starts_with(" <TIME>"));
    }

    #[test]
    fn test_filter_rules_apply_all_w_header() {
        let rules = FilterRules::w_rules();
        let input = " 10:30:45 up 1 day, 2:30, 2 users, load average: 0.15, 0.10, 0.05";
        let result = FilterRules::apply_all(&rules, input);
        // 验证所有动态值都被替换
        assert!(result.contains("<TIME>"));
        assert!(result.contains("<UPTIME>"));
        assert!(result.contains("<N> users"));
        assert!(result.contains("<LOAD>"));
    }

    #[test]
    fn test_filter_rules_apply_all_empty_rules() {
        let rules: Vec<FilterRule> = vec![];
        let input = "unchanged text";
        let result = FilterRules::apply_all(&rules, input);
        assert_eq!(result, "unchanged text");
    }

    #[test]
    fn test_filter_rules_idempotent() {
        // 属性 2: 过滤对比幂等性 - 对 S 应用 R 两次的结果应与应用一次的结果相同
        let rules = FilterRules::w_rules();
        let input = " 10:30:45 up 1 day, 2:30, 2 users, load average: 0.15, 0.10, 0.05";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤规则应该是幂等的");
    }
    // ========================================================================
    // Comparator 测试
    // ========================================================================

    #[test]
    fn test_comparator_new() {
        let rules = FilterRules::w_rules();
        let comparator = Comparator::new(rules);
        assert!(!comparator.filter_rules.is_empty());
    }

    #[test]
    fn test_comparator_with_w_rules() {
        let comparator = Comparator::with_w_rules();
        assert!(!comparator.filter_rules.is_empty());
    }

    #[test]
    fn test_comparator_default() {
        let comparator = Comparator::default();
        assert!(!comparator.filter_rules.is_empty());
    }

    #[test]
    fn test_comparator_stdout_exact_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello world".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "hello world".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare_stdout_exact(&our_result, &system_result);
        assert!(result.is_matched());
        assert_eq!(result.mode, CompareMode::StdoutExact);
        assert!(result.diff.is_none());
    }

    #[test]
    fn test_comparator_stdout_exact_mismatch() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello world".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "hello earth".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare_stdout_exact(&our_result, &system_result);
        assert!(!result.is_matched());
        assert_eq!(result.mode, CompareMode::StdoutExact);
        assert!(result.diff.is_some());
    }

    #[test]
    fn test_comparator_stdout_filtered_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: " 10:30:45 up 1 day, 2:30, 2 users, load average: 0.15, 0.10, 0.05".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: " 11:45:00 up 2 days, 3:45, 2 users, load average: 0.20, 0.15, 0.10".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare_stdout_filtered(&our_result, &system_result);
        assert!(result.is_matched());
        assert_eq!(result.mode, CompareMode::StdoutFiltered);
        assert!(result.diff.is_none());
    }

    #[test]
    fn test_comparator_stdout_filtered_mismatch() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: " 10:30:45 up 1 day, 2:30, 2 users, load average: 0.15, 0.10, 0.05\nUSER TTY FROM".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: " 11:45:00 up 2 days, 3:45, 2 users, load average: 0.20, 0.15, 0.10\nUSER TTY LOGIN".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare_stdout_filtered(&our_result, &system_result);
        assert!(!result.is_matched());
        assert_eq!(result.mode, CompareMode::StdoutFiltered);
        assert!(result.diff.is_some());
    }

    #[test]
    fn test_comparator_stderr_exact_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: String::new(),
            stderr: "error message".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: String::new(),
            stderr: "error message".to_string(),
            exit_code: 1,
        };

        let result = comparator.compare_stderr_exact(&our_result, &system_result);
        assert!(result.is_matched());
        assert_eq!(result.mode, CompareMode::StderrExact);
        assert!(result.diff.is_none());
    }

    #[test]
    fn test_comparator_stderr_exact_mismatch() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: String::new(),
            stderr: "error: file not found".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: String::new(),
            stderr: "error: permission denied".to_string(),
            exit_code: 1,
        };

        let result = comparator.compare_stderr_exact(&our_result, &system_result);
        assert!(!result.is_matched());
        assert_eq!(result.mode, CompareMode::StderrExact);
        assert!(result.diff.is_some());
    }

    #[test]
    fn test_comparator_exit_code_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare_exit_code(&our_result, &system_result);
        assert!(result.is_matched());
        assert_eq!(result.mode, CompareMode::ExitCode);
        assert!(result.diff.is_none());
        assert_eq!(result.our_value, "0");
        assert_eq!(result.system_value, "0");
    }

    #[test]
    fn test_comparator_exit_code_mismatch() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };

        let result = comparator.compare_exit_code(&our_result, &system_result);
        assert!(!result.is_matched());
        assert_eq!(result.mode, CompareMode::ExitCode);
        assert!(result.diff.is_some());
        assert!(result.diff.as_ref().unwrap().contains("退出码不同"));
        assert_eq!(result.our_value, "0");
        assert_eq!(result.system_value, "1");
    }

    #[test]
    fn test_comparator_compare_single_mode() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare(
            &our_result,
            &system_result,
            &[CompareMode::StdoutExact],
        );
        assert!(result.is_success());
        assert_eq!(result.results.len(), 1);
        assert_eq!(result.results[0].mode, CompareMode::StdoutExact);
    }

    #[test]
    fn test_comparator_compare_multiple_modes_all_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: "warning".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: "warning".to_string(),
            exit_code: 0,
        };

        let result = comparator.compare(
            &our_result,
            &system_result,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );
        assert!(result.is_success());
        assert_eq!(result.results.len(), 3);
        assert!(result.results.iter().all(|r| r.is_matched()));
    }

    #[test]
    fn test_comparator_compare_multiple_modes_partial_match() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: "warning".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "world".to_string(),
            stderr: "warning".to_string(),
            exit_code: 0,
        };

        let result = comparator.compare(
            &our_result,
            &system_result,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );
        assert!(!result.is_success());
        assert_eq!(result.results.len(), 3);
        assert_eq!(result.failures().len(), 1);
        assert_eq!(result.failures()[0].mode, CompareMode::StdoutExact);
    }

    #[test]
    fn test_comparator_compare_get_result() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };

        let result = comparator.compare(
            &our_result,
            &system_result,
            &[CompareMode::StdoutExact, CompareMode::ExitCode],
        );

        let stdout_result = result.get_result(CompareMode::StdoutExact);
        assert!(stdout_result.is_some());
        assert!(stdout_result.unwrap().is_matched());

        let stderr_result = result.get_result(CompareMode::StderrExact);
        assert!(stderr_result.is_none());
    }

    #[test]
    fn test_comparator_compare_empty_modes() {
        let comparator = Comparator::with_w_rules();
        let our_result = CommandResult {
            stdout: "hello".to_string(),
            stderr: String::new(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "world".to_string(),
            stderr: String::new(),
            exit_code: 1,
        };

        let result = comparator.compare(&our_result, &system_result, &[]);
        assert!(result.is_success());
        assert!(result.results.is_empty());
    }

    // ========================================================================
    // 属性测试：完全对比正确性（需求 3.7）
    // ========================================================================

    #[test]
    fn test_property_exact_compare_reflexive() {
        // 属性：自反性 - 任何输出与自身对比应该匹配
        let comparator = Comparator::with_w_rules();
        let result = CommandResult {
            stdout: "test output\nline 2".to_string(),
            stderr: "test error".to_string(),
            exit_code: 42,
        };

        let stdout_result = comparator.compare_stdout_exact(&result, &result);
        assert!(stdout_result.is_matched(), "stdout 自反性失败");

        let stderr_result = comparator.compare_stderr_exact(&result, &result);
        assert!(stderr_result.is_matched(), "stderr 自反性失败");
    }

    #[test]
    fn test_property_exact_compare_symmetric() {
        // 属性：对称性 - compare(A, B) 应该与 compare(B, A) 产生相同的匹配结果
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output 1".to_string(),
            stderr: "error 1".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "output 2".to_string(),
            stderr: "error 2".to_string(),
            exit_code: 1,
        };

        let stdout_ab = comparator.compare_stdout_exact(&result1, &result2);
        let stdout_ba = comparator.compare_stdout_exact(&result2, &result1);
        assert_eq!(
            stdout_ab.is_matched(),
            stdout_ba.is_matched(),
            "stdout 对称性失败"
        );

        let stderr_ab = comparator.compare_stderr_exact(&result1, &result2);
        let stderr_ba = comparator.compare_stderr_exact(&result2, &result1);
        assert_eq!(
            stderr_ab.is_matched(),
            stderr_ba.is_matched(),
            "stderr 对称性失败"
        );
    }

    #[test]
    fn test_property_exact_compare_transitive() {
        // 属性：传递性 - 如果 A == B 且 B == C，则 A == C
        let comparator = Comparator::with_w_rules();
        let result_a = CommandResult {
            stdout: "same output".to_string(),
            stderr: "same error".to_string(),
            exit_code: 0,
        };
        let result_b = CommandResult {
            stdout: "same output".to_string(),
            stderr: "same error".to_string(),
            exit_code: 0,
        };
        let result_c = CommandResult {
            stdout: "same output".to_string(),
            stderr: "same error".to_string(),
            exit_code: 0,
        };

        let stdout_ab = comparator.compare_stdout_exact(&result_a, &result_b);
        let stdout_bc = comparator.compare_stdout_exact(&result_b, &result_c);
        let stdout_ac = comparator.compare_stdout_exact(&result_a, &result_c);

        assert!(stdout_ab.is_matched() && stdout_bc.is_matched());
        assert!(stdout_ac.is_matched(), "stdout 传递性失败");

        let stderr_ab = comparator.compare_stderr_exact(&result_a, &result_b);
        let stderr_bc = comparator.compare_stderr_exact(&result_b, &result_c);
        let stderr_ac = comparator.compare_stderr_exact(&result_a, &result_c);

        assert!(stderr_ab.is_matched() && stderr_bc.is_matched());
        assert!(stderr_ac.is_matched(), "stderr 传递性失败");
    }

    #[test]
    fn test_property_exact_compare_empty_strings() {
        // 属性：空字符串处理 - 空字符串应该与空字符串匹配
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };

        let stdout_result = comparator.compare_stdout_exact(&result1, &result2);
        assert!(stdout_result.is_matched(), "空 stdout 对比失败");

        let stderr_result = comparator.compare_stderr_exact(&result1, &result2);
        assert!(stderr_result.is_matched(), "空 stderr 对比失败");
    }

    // ========================================================================
    // 属性测试：退出码对比正确性（需求 3.8）
    // ========================================================================

    #[test]
    fn test_property_exit_code_reflexive() {
        // 属性：自反性 - 任何退出码与自身对比应该匹配
        let comparator = Comparator::with_w_rules();
        for code in [0, 1, 2, 127, 255] {
            let result = CommandResult {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: code,
            };
            let compare_result = comparator.compare_exit_code(&result, &result);
            assert!(
                compare_result.is_matched(),
                "退出码 {} 自反性失败",
                code
            );
        }
    }

    #[test]
    fn test_property_exit_code_symmetric() {
        // 属性：对称性 - compare(A, B) 应该与 compare(B, A) 产生相同的匹配结果
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };

        let ab = comparator.compare_exit_code(&result1, &result2);
        let ba = comparator.compare_exit_code(&result2, &result1);
        assert_eq!(ab.is_matched(), ba.is_matched(), "退出码对称性失败");
    }

    #[test]
    fn test_property_exit_code_deterministic() {
        // 属性：确定性 - 相同输入应该产生相同结果
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };

        let first = comparator.compare_exit_code(&result1, &result2);
        let second = comparator.compare_exit_code(&result1, &result2);
        assert_eq!(
            first.is_matched(),
            second.is_matched(),
            "退出码对比不确定"
        );
    }

    #[test]
    fn test_property_exit_code_match_iff_equal() {
        // 属性：匹配当且仅当相等 - 退出码匹配应该等价于退出码相等
        let comparator = Comparator::with_w_rules();
        for code1 in [0, 1, 2] {
            for code2 in [0, 1, 2] {
                let result1 = CommandResult {
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: code1,
                };
                let result2 = CommandResult {
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: code2,
                };

                let compare_result = comparator.compare_exit_code(&result1, &result2);
                assert_eq!(
                    compare_result.is_matched(),
                    code1 == code2,
                    "退出码 {} vs {} 匹配性不一致",
                    code1,
                    code2
                );
            }
        }
    }

    // ========================================================================
    // 属性测试：组合对比完整性（需求 3.9）
    // ========================================================================

    #[test]
    fn test_property_combine_all_modes_included() {
        // 属性：完整性 - 组合对比应该包含所有请求的模式
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };

        let modes = vec![
            CompareMode::StdoutExact,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
            CompareMode::ExitCode,
        ];

        let result = comparator.compare(&result1, &result2, &modes);
        assert_eq!(result.results.len(), modes.len(), "结果数量不匹配");

        for mode in &modes {
            assert!(
                result.get_result(*mode).is_some(),
                "缺少模式 {:?} 的结果",
                mode
            );
        }
    }

    #[test]
    fn test_property_combine_order_independence() {
        // 属性：顺序无关性 - 对比模式的顺序不应影响最终结果
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };

        let modes1 = vec![
            CompareMode::StdoutExact,
            CompareMode::ExitCode,
            CompareMode::StderrExact,
        ];
        let modes2 = vec![
            CompareMode::ExitCode,
            CompareMode::StderrExact,
            CompareMode::StdoutExact,
        ];

        let compare_result1 = comparator.compare(&result1, &result2, &modes1);
        let compare_result2 = comparator.compare(&result1, &result2, &modes2);

        assert_eq!(compare_result1.is_success(), compare_result2.is_success(), "顺序影响了结果");
        assert_eq!(compare_result1.results.len(), compare_result2.results.len(), "结果数量不同");
    }

    #[test]
    fn test_property_combine_consistency() {
        // 属性：一致性 - 组合对比的结果应该与单独对比的结果一致
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "different".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
        };

        // 单独对比
        let stdout_single = comparator.compare_stdout_exact(&result1, &result2);
        let stderr_single = comparator.compare_stderr_exact(&result1, &result2);
        let exit_single = comparator.compare_exit_code(&result1, &result2);

        // 组合对比
        let combined = comparator.compare(
            &result1,
            &result2,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );

        let stdout_combined = combined.get_result(CompareMode::StdoutExact).unwrap();
        let stderr_combined = combined.get_result(CompareMode::StderrExact).unwrap();
        let exit_combined = combined.get_result(CompareMode::ExitCode).unwrap();

        assert_eq!(
            stdout_single.is_matched(),
            stdout_combined.is_matched(),
            "stdout 对比不一致"
        );
        assert_eq!(
            stderr_single.is_matched(),
            stderr_combined.is_matched(),
            "stderr 对比不一致"
        );
        assert_eq!(
            exit_single.is_matched(),
            exit_combined.is_matched(),
            "exit_code 对比不一致"
        );
    }

    #[test]
    fn test_property_combine_all_match_implies_success() {
        // 属性：全部匹配蕴含成功 - 如果所有单项对比都匹配，组合结果应该成功
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };

        let combined = comparator.compare(
            &result1,
            &result2,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );

        assert!(
            combined.results.iter().all(|r| r.is_matched()),
            "不是所有结果都匹配"
        );
        assert!(combined.is_success(), "组合结果应该成功");
    }

    #[test]
    fn test_property_combine_any_fail_implies_failure() {
        // 属性：任一失败蕴含失败 - 如果任何单项对比失败，组合结果应该失败
        let comparator = Comparator::with_w_rules();
        let result1 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 0,
        };
        let result2 = CommandResult {
            stdout: "output".to_string(),
            stderr: "error".to_string(),
            exit_code: 1, // 退出码不同
        };

        let combined = comparator.compare(
            &result1,
            &result2,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );

        assert!(
            combined.results.iter().any(|r| !r.is_matched()),
            "应该有失败的结果"
        );
        assert!(!combined.is_success(), "组合结果应该失败");
        assert_eq!(combined.failures().len(), 1, "应该有一个失败");
    }
}
