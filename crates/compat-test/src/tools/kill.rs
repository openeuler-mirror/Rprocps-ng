//! kill 命令兼容性测试支持
//!
//! 提供 kill 命令专用的过滤规则和测试辅助函数

use crate::{CommandRunner, Comparator, CompareMode, FilterRule, TestLogger};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Duration;

#[cfg(test)]
use crate::FilterRules;

/// kill 命令特定的过滤规则
pub struct KillFilterRules;

impl KillFilterRules {
    /// 获取 kill 命令的所有过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - PID 数值
    /// - 多余空格规范化
    /// - 行首行尾空白
    pub fn all() -> Vec<FilterRule> {
        vec![Self::pid_rule(), Self::space_rule(), Self::trim_rule()]
    }

    /// 获取错误消息专用的过滤规则
    ///
    /// 用于错误处理测试，规范化程序路径差异
    /// 将 `/path/to/kill:` 或 `kill:` 统一替换为 `<PROG>:`
    pub fn error_rules() -> Vec<FilterRule> {
        vec![Self::program_path_rule()]
    }

    /// 程序路径规范化规则
    ///
    /// 将错误消息中的程序路径（如 `/usr/bin/kill:` 或 `/path/to/kill:`）
    /// 统一替换为 `<PROG>:`，以消除路径差异
    pub fn program_path_rule() -> FilterRule {
        // 匹配行首的路径或程序名，后跟冒号
        // 例如: "/usr/bin/kill:" 或 "kill:" 或 "/home/user/target/debug/kill:"
        FilterRule::new("program_path", r"^[^\s:]+kill:", "<PROG>:").expect("无效的程序路径模式")
    }

    /// PID 过滤规则
    ///
    /// 将 PID 数值替换为 `<PID>`
    pub fn pid_rule() -> FilterRule {
        FilterRule::new("pid", r"\b\d+\b", "<PID>").expect("无效的 PID 模式")
    }

    /// 空格规范化规则
    ///
    /// 将多个连续空格替换为单个空格
    pub fn space_rule() -> FilterRule {
        FilterRule::new("spaces", r" +", " ").expect("无效的空格模式")
    }

    /// 行首行尾空白过滤规则
    ///
    /// 移除每行开头和结尾的空白字符
    pub fn trim_rule() -> FilterRule {
        FilterRule::new("trim", r"(?m)^\s+|\s+$", "").expect("无效的 trim 模式")
    }
}

/// 创建 kill 命令专用的对比器
pub fn create_kill_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(KillFilterRules::all())
        .build()
}

/// 创建 kill 命令错误测试专用的对比器
///
/// 包含程序路径规范化规则，用于消除路径差异
pub fn create_kill_error_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(KillFilterRules::error_rules())
        .build()
}

/// 获取 kill 命令运行器
pub fn get_kill_runner() -> CommandRunner {
    CommandRunner::new("kill")
}

/// 检查是否有系统 kill 命令可用
pub fn has_system_kill() -> bool {
    get_kill_runner().has_system_command()
}

/// 运行 kill 兼容性测试（指定日志名称）
///
/// 自动处理系统命令检查、命令执行、对比、日志记录和断言
///
/// # 参数
///
/// * `log_name` - 日志文件名称（不含后缀，如 "kill_list" 生成 "kill_list_compat.log"）
/// * `test_name` - 测试名称（用于错误消息和日志）
/// * `args` - 命令行参数
/// * `modes` - 对比模式列表
///
/// # 日志
///
/// 测试日志保存在 `target/compat-logs/{log_name}_compat.log`
///
/// # 示例
///
/// ```ignore
/// run_kill_compat_test_with_log(
///     "kill_list",
///     "test_list_short",
///     &["-l"],
///     &[CompareMode::ExitCode, CompareMode::StdoutExact, CompareMode::StderrExact],
/// );
/// ```
pub fn run_kill_compat_test_with_log(
    log_name: &str,
    test_name: &str,
    args: &[&str],
    modes: &[CompareMode],
) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 kill 命令执行失败");

    let comparator = create_kill_comparator();
    let result = comparator.compare(&our, &system, modes);

    // 记录测试日志
    match TestLogger::new(log_name) {
        Ok(mut logger) => {
            if let Err(e) = logger.log_comparison(test_name, args, &our, &system, &result) {
                eprintln!("警告: 无法记录测试日志: {}", e);
            }

            // 如果测试失败，记录详细的 diff
            if !result.is_success() {
                let _ = logger.log_diff(&our.stdout, &system.stdout);
            }
        }
        Err(e) => {
            eprintln!("警告: 无法创建日志记录器: {}", e);
        }
    }

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, args)
    );
}

/// 运行 kill 错误处理兼容性测试
///
/// 专门用于测试无效选项等错误处理场景。
/// 由于系统 kill 和我们的实现使用不同的 argv[0]，
/// stderr 中的程序路径会不同，此函数会过滤掉 stderr 中的路径差异。
/// stdout 为空，使用严格对比。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `args` - 命令行参数
///
/// # 示例
///
/// ```ignore
/// run_kill_error_compat_test(
///     "kill_error",
///     "test_invalid_option",
///     &["--invalid"],
/// );
/// ```
pub fn run_kill_error_compat_test(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 kill 命令执行失败");

    // 使用错误测试专用的对比器（用于 stderr 路径过滤）
    let comparator = create_kill_error_comparator();

    // stdout 为空，使用严格对比；stderr 包含路径，使用过滤对比
    let modes = &[
        CompareMode::ExitCode,
        CompareMode::StdoutExact,
        CompareMode::StderrFiltered,
    ];

    let result = comparator.compare(&our, &system, modes);

    // 记录测试日志
    match TestLogger::new(log_name) {
        Ok(mut logger) => {
            if let Err(e) = logger.log_comparison(test_name, args, &our, &system, &result) {
                eprintln!("警告: 无法记录测试日志: {}", e);
            }

            if !result.is_success() {
                let _ = logger.log_diff(&our.stderr, &system.stderr);
            }
        }
        Err(e) => {
            eprintln!("警告: 无法创建日志记录器: {}", e);
        }
    }

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, args)
    );
}

// ============================================================================
// 效果测试支持
// ============================================================================

/// 测试进程管理器
///
/// 用于创建和管理测试子进程，验证信号发送的实际效果。
/// 实现了 `Drop` trait 确保进程被正确清理。
///
/// # 示例
///
/// ```rust,no_run
/// use compat_test::tools::kill::TestProcess;
///
/// // 启动一个 sleep 进程
/// let mut process = TestProcess::spawn_sleep(60).unwrap();
/// let pid = process.pid();
///
/// // 检查进程是否在运行
/// assert!(process.is_running());
///
/// // 终止进程
/// process.kill().unwrap();
/// ```
pub struct TestProcess {
    child: Child,
    pid: i32,
}

impl TestProcess {
    /// 启动一个 sleep 进程作为测试目标
    ///
    /// # 参数
    ///
    /// * `seconds` - sleep 的秒数
    ///
    /// # 返回值
    ///
    /// 返回 `TestProcess` 实例，如果启动失败则返回错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use compat_test::tools::kill::TestProcess;
    ///
    /// let process = TestProcess::spawn_sleep(60).unwrap();
    /// println!("Started sleep process with PID: {}", process.pid());
    /// ```
    pub fn spawn_sleep(seconds: u32) -> std::io::Result<Self> {
        let child = Command::new("sleep")
            .arg(seconds.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;

        let pid = child.id() as i32;
        Ok(Self { child, pid })
    }

    /// 启动一个自定义命令作为测试目标
    ///
    /// # 参数
    ///
    /// * `command` - 要执行的命令
    /// * `args` - 命令参数
    ///
    /// # 返回值
    ///
    /// 返回 `TestProcess` 实例，如果启动失败则返回错误
    pub fn spawn(command: &str, args: &[&str]) -> std::io::Result<Self> {
        let child = Command::new(command)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let pid = child.id() as i32;
        Ok(Self { child, pid })
    }

    /// 获取进程 PID
    pub fn pid(&self) -> i32 {
        self.pid
    }

    /// 检查进程是否仍在运行
    ///
    /// 使用 `try_wait()` 非阻塞检查进程状态
    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_none()
    }

    /// 等待进程结束并返回退出状态
    ///
    /// 此方法会阻塞直到进程结束
    pub fn wait(&mut self) -> std::io::Result<ExitStatus> {
        self.child.wait()
    }

    /// 等待进程结束，带超时
    ///
    /// # 参数
    ///
    /// * `timeout` - 最大等待时间
    ///
    /// # 返回值
    ///
    /// 如果进程在超时前结束，返回 `Some(ExitStatus)`；
    /// 如果超时，返回 `None`
    pub fn wait_timeout(&mut self, timeout: Duration) -> Option<ExitStatus> {
        let start = std::time::Instant::now();
        let poll_interval = Duration::from_millis(10);

        while start.elapsed() < timeout {
            if let Ok(Some(status)) = self.child.try_wait() {
                return Some(status);
            }
            std::thread::sleep(poll_interval);
        }

        // 最后再检查一次
        self.child.try_wait().ok().flatten()
    }

    /// 强制终止进程（清理用）
    ///
    /// 向进程发送 SIGKILL 信号
    pub fn kill(&mut self) -> std::io::Result<()> {
        self.child.kill()
    }
}

impl Drop for TestProcess {
    fn drop(&mut self) {
        // 确保进程被清理
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 效果测试结果
#[derive(Debug)]
pub struct EffectTestResult {
    /// 我们的 kill 命令退出码
    pub our_exit_code: i32,
    /// 系统 kill 命令退出码
    pub system_exit_code: i32,
    /// 我们的 kill 命令执行后进程是否终止
    pub our_process_terminated: bool,
    /// 系统 kill 命令执行后进程是否终止
    pub system_process_terminated: bool,
}

impl EffectTestResult {
    /// 检查效果测试是否成功
    ///
    /// 成功条件：
    /// 1. 退出码一致
    /// 2. 进程终止状态一致
    pub fn is_success(&self) -> bool {
        self.our_exit_code == self.system_exit_code
            && self.our_process_terminated == self.system_process_terminated
    }

    /// 生成错误消息
    pub fn error_message(&self, test_name: &str, signal: &str, pid: i32) -> String {
        let mut msg = format!(
            "效果测试失败: {} (signal={}, pid={})\n",
            test_name, signal, pid
        );
        if self.our_exit_code != self.system_exit_code {
            msg.push_str(&format!(
                "  退出码不一致: our={}, system={}\n",
                self.our_exit_code, self.system_exit_code
            ));
        }
        if self.our_process_terminated != self.system_process_terminated {
            msg.push_str(&format!(
                "  进程终止状态不一致: our={}, system={}\n",
                self.our_process_terminated, self.system_process_terminated
            ));
        }
        msg
    }
}

// ============================================================================
// 效果测试日志记录辅助函数
// ============================================================================

/// 记录效果测试结果到日志
fn log_effect_test_result(
    log_name: &str,
    test_name: &str,
    signal: &str,
    result: &EffectTestResult,
    our_pid: Option<i32>,
    system_pid: Option<i32>,
) {
    if let Ok(mut logger) = TestLogger::new(log_name) {
        let args_str = format!("-s {} <PID>", signal);
        let our_stdout = format!(
            "exit_code={}, terminated={}",
            result.our_exit_code, result.our_process_terminated
        );
        let system_stdout = format!(
            "exit_code={}, terminated={}",
            result.system_exit_code, result.system_process_terminated
        );

        let our_result = crate::CommandResult::new(our_stdout, String::new(), result.our_exit_code);
        let system_result =
            crate::CommandResult::new(system_stdout, String::new(), result.system_exit_code);

        let mut compare_result = crate::CompareResult::new();
        let exit_code_match = result.our_exit_code == result.system_exit_code;
        let terminated_match = result.our_process_terminated == result.system_process_terminated;

        if exit_code_match {
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::ExitCode,
                result.our_exit_code.to_string(),
                result.system_exit_code.to_string(),
            ));
        } else {
            compare_result.add(crate::SingleCompareResult::failure(
                crate::CompareMode::ExitCode,
                result.our_exit_code.to_string(),
                result.system_exit_code.to_string(),
                format!(
                    "our={}, system={}",
                    result.our_exit_code, result.system_exit_code
                ),
            ));
        }

        if terminated_match {
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::StdoutExact,
                result.our_process_terminated.to_string(),
                result.system_process_terminated.to_string(),
            ));
        } else {
            compare_result.add(crate::SingleCompareResult::failure(
                crate::CompareMode::StdoutExact,
                result.our_process_terminated.to_string(),
                result.system_process_terminated.to_string(),
                format!(
                    "our_terminated={}, system_terminated={}",
                    result.our_process_terminated, result.system_process_terminated
                ),
            ));
        }

        let _ = logger.log_comparison(
            test_name,
            &[&args_str],
            &our_result,
            &system_result,
            &compare_result,
        );

        // 添加额外的 PID 信息
        if let (Some(our_pid), Some(system_pid)) = (our_pid, system_pid) {
            let _ = logger.writeln(&format!(
                "测试进程 PID: our={}, system={}",
                our_pid, system_pid
            ));
        }
        // logger 会在 drop 时自动调用 finish()
    }
}

/// 记录终止测试结果到日志
fn log_terminate_test_result(
    log_name: &str,
    test_name: &str,
    signal: &str,
    pid: i32,
    exit_code: i32,
    terminated: bool,
) {
    if let Ok(mut logger) = TestLogger::new(log_name) {
        let args_str = format!("-s {} {}", signal, pid);
        let our_stdout = format!("exit_code={}, terminated={}", exit_code, terminated);
        let system_stdout = "exit_code=0, terminated=true (expected)".to_string();

        let our_result = crate::CommandResult::new(our_stdout, String::new(), exit_code);
        let system_result = crate::CommandResult::new(system_stdout, String::new(), 0);

        let mut compare_result = crate::CompareResult::new();
        let success = exit_code == 0 && terminated;

        if success {
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::ExitCode,
                exit_code.to_string(),
                "0".to_string(),
            ));
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::StdoutExact,
                terminated.to_string(),
                "true".to_string(),
            ));
        } else {
            if exit_code != 0 {
                compare_result.add(crate::SingleCompareResult::failure(
                    crate::CompareMode::ExitCode,
                    exit_code.to_string(),
                    "0".to_string(),
                    format!("expected 0, got {}", exit_code),
                ));
            }
            if !terminated {
                compare_result.add(crate::SingleCompareResult::failure(
                    crate::CompareMode::StdoutExact,
                    terminated.to_string(),
                    "true".to_string(),
                    "process should be terminated".to_string(),
                ));
            }
        }

        let _ = logger.log_comparison(
            test_name,
            &[&args_str],
            &our_result,
            &system_result,
            &compare_result,
        );
    }
}

/// 记录信号 0 测试结果到日志
fn log_signal_zero_test_result(
    log_name: &str,
    test_name: &str,
    pid: i32,
    our_exit_code: i32,
    system_exit_code: i32,
    expect_success: bool,
) {
    if let Ok(mut logger) = TestLogger::new(log_name) {
        let args_str = format!("-0 {}", pid);
        let our_stdout = format!("exit_code={}", our_exit_code);
        let system_stdout = format!("exit_code={}", system_exit_code);

        let our_result = crate::CommandResult::new(our_stdout, String::new(), our_exit_code);
        let system_result =
            crate::CommandResult::new(system_stdout, String::new(), system_exit_code);

        let mut compare_result = crate::CompareResult::new();
        let exit_code_match = our_exit_code == system_exit_code;

        if exit_code_match {
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::ExitCode,
                our_exit_code.to_string(),
                system_exit_code.to_string(),
            ));
        } else {
            compare_result.add(crate::SingleCompareResult::failure(
                crate::CompareMode::ExitCode,
                our_exit_code.to_string(),
                system_exit_code.to_string(),
                format!("our={}, system={}", our_exit_code, system_exit_code),
            ));
        }

        let _ = logger.log_comparison(
            test_name,
            &[&args_str],
            &our_result,
            &system_result,
            &compare_result,
        );

        let _ = logger.writeln(&format!("Expected success: {}", expect_success));
    }
}

/// 权限测试结果
struct PermissionTestResult<'a> {
    signal: &'a str,
    pid: i32,
    our_exit_code: i32,
    our_stderr: &'a str,
    system_exit_code: i32,
    system_stderr: &'a str,
}

/// 记录权限测试结果到日志
fn log_permission_test_result(log_name: &str, test_name: &str, result: &PermissionTestResult) {
    if let Ok(mut logger) = TestLogger::new(log_name) {
        let args_str = format!("-s {} {}", result.signal, result.pid);

        let our_result = crate::CommandResult::new(
            String::new(),
            result.our_stderr.to_string(),
            result.our_exit_code,
        );
        let system_result = crate::CommandResult::new(
            String::new(),
            result.system_stderr.to_string(),
            result.system_exit_code,
        );

        let mut compare_result = crate::CompareResult::new();
        let exit_code_match = result.our_exit_code == result.system_exit_code;

        if exit_code_match {
            compare_result.add(crate::SingleCompareResult::success(
                crate::CompareMode::ExitCode,
                result.our_exit_code.to_string(),
                result.system_exit_code.to_string(),
            ));
        } else {
            compare_result.add(crate::SingleCompareResult::failure(
                crate::CompareMode::ExitCode,
                result.our_exit_code.to_string(),
                result.system_exit_code.to_string(),
                format!(
                    "our={}, system={}",
                    result.our_exit_code, result.system_exit_code
                ),
            ));
        }

        let _ = logger.log_comparison(
            test_name,
            &[&args_str],
            &our_result,
            &system_result,
            &compare_result,
        );
    }
}

/// 运行 kill 效果测试
///
/// 对比系统 kill 和我们的 kill 发送信号的实际效果。
/// 创建两个相同的测试进程，分别使用系统 kill 和我们的 kill 发送信号，
/// 然后对比退出码和进程终止状态。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `signal` - 信号名称或编号（如 "TERM"、"KILL"、"15"）
///
/// # 示例
///
/// ```rust,no_run
/// use compat_test::tools::kill::run_kill_effect_test;
///
/// run_kill_effect_test("kill_effect", "test_sigterm", "TERM");
/// ```
pub fn run_kill_effect_test(log_name: &str, test_name: &str, signal: &str) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过效果测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    // 创建两个测试进程
    let mut our_process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");
    let mut system_process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");

    let our_pid = our_process.pid();
    let system_pid = system_process.pid();

    // 等待进程启动
    std::thread::sleep(Duration::from_millis(100));

    // 使用我们的 kill 发送信号
    let our_result = runner.run_our(&["-s", signal, &our_pid.to_string()]);

    // 使用系统 kill 发送信号
    let system_result = runner
        .run_system(&["-s", signal, &system_pid.to_string()])
        .expect("系统 kill 命令执行失败");

    // 等待进程响应信号
    std::thread::sleep(Duration::from_millis(200));

    // 检查进程是否终止
    let our_terminated = !our_process.is_running();
    let system_terminated = !system_process.is_running();

    let result = EffectTestResult {
        our_exit_code: our_result.exit_code,
        system_exit_code: system_result.exit_code,
        our_process_terminated: our_terminated,
        system_process_terminated: system_terminated,
    };

    // 记录测试日志
    log_effect_test_result(
        log_name,
        test_name,
        signal,
        &result,
        Some(our_pid),
        Some(system_pid),
    );

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, signal, our_pid)
    );
}

/// 运行进程终止效果测试
///
/// 验证信号能正确终止进程。专门用于测试 SIGTERM 和 SIGKILL 等终止信号。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `signal` - 信号名称或编号
pub fn run_kill_terminate_test(log_name: &str, test_name: &str, signal: &str) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过终止测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    // 创建测试进程
    let mut process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");
    let pid = process.pid();

    // 确保进程正在运行
    assert!(process.is_running(), "测试进程应该正在运行");

    // 等待进程启动
    std::thread::sleep(Duration::from_millis(100));

    // 使用我们的 kill 发送信号
    let our_result = runner.run_our(&["-s", signal, &pid.to_string()]);

    // 等待进程响应信号
    let terminated = process.wait_timeout(Duration::from_secs(2)).is_some();

    // 记录测试日志
    log_terminate_test_result(
        log_name,
        test_name,
        signal,
        pid,
        our_result.exit_code,
        terminated,
    );

    assert_eq!(our_result.exit_code, 0, "kill 命令应该成功执行");
    assert!(terminated, "进程应该被信号 {} 终止", signal);
}

/// 运行进程组信号效果测试
///
/// 验证信号能正确发送到进程组。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `signal` - 信号名称或编号
///
/// # 注意
///
/// 进程组测试需要特殊权限，某些测试可能会被跳过。
pub fn run_kill_process_group_effect_test(log_name: &str, test_name: &str, signal: &str) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过进程组测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    // 创建测试进程
    let mut process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");
    let pid = process.pid();

    // 等待进程启动
    std::thread::sleep(Duration::from_millis(100));

    // 使用负数 PID 发送信号到进程组
    // 注意：这里使用进程自己的 PID 的负数，实际上是发送到该进程所在的进程组
    let neg_pid = format!("-{}", pid);

    // 使用我们的 kill 发送信号
    let our_result = runner.run_our(&["-s", signal, &neg_pid]);

    // 使用系统 kill 发送信号（创建新进程测试）
    let mut system_process = TestProcess::spawn_sleep(60).expect("无法创建测试进程");
    let system_pid = system_process.pid();
    std::thread::sleep(Duration::from_millis(100));

    let system_neg_pid = format!("-{}", system_pid);
    let system_result = runner
        .run_system(&["-s", signal, &system_neg_pid])
        .expect("系统 kill 命令执行失败");

    // 等待进程响应信号
    std::thread::sleep(Duration::from_millis(200));

    // 检查进程是否终止
    let our_terminated = !process.is_running();
    let system_terminated = !system_process.is_running();

    let result = EffectTestResult {
        our_exit_code: our_result.exit_code,
        system_exit_code: system_result.exit_code,
        our_process_terminated: our_terminated,
        system_process_terminated: system_terminated,
    };

    // 记录测试日志
    log_effect_test_result(
        log_name,
        test_name,
        signal,
        &result,
        Some(pid),
        Some(system_pid),
    );

    // 对比退出码
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "进程组信号发送退出码应该一致"
    );

    // 对比终止状态
    assert_eq!(
        our_terminated, system_terminated,
        "进程组信号发送效果应该一致"
    );
}

/// 运行信号 0 检测测试
///
/// 验证使用信号 0 检测进程存在性的行为与系统 kill 一致。
/// 信号 0 不会实际发送信号，只检查进程是否存在且有权限发送信号。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `pid` - 要检测的进程 PID
/// * `expect_success` - 是否期望成功（进程存在且有权限）
pub fn run_kill_signal_zero_test(log_name: &str, test_name: &str, pid: i32, expect_success: bool) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过信号 0 测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let pid_str = pid.to_string();

    // 使用我们的 kill 发送信号 0
    let our_result = runner.run_our(&["-0", &pid_str]);

    // 使用系统 kill 发送信号 0
    let system_result = runner
        .run_system(&["-0", &pid_str])
        .expect("系统 kill 命令执行失败");

    // 记录测试日志
    log_signal_zero_test_result(
        log_name,
        test_name,
        pid,
        our_result.exit_code,
        system_result.exit_code,
        expect_success,
    );

    // 对比退出码
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "信号 0 检测退出码应该一致: our={}, system={}",
        our_result.exit_code, system_result.exit_code
    );

    // 验证期望结果
    if expect_success {
        assert_eq!(our_result.exit_code, 0, "信号 0 检测应该成功");
    } else {
        assert_ne!(our_result.exit_code, 0, "信号 0 检测应该失败");
    }
}

/// 运行权限错误测试
///
/// 验证向无权限的进程发送信号时的错误处理与系统 kill 一致。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `pid` - 无权限的进程 PID（通常是 PID 1 或其他系统进程）
/// * `signal` - 信号名称或编号
pub fn run_kill_permission_error_test(log_name: &str, test_name: &str, pid: i32, signal: &str) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过权限测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let pid_str = pid.to_string();

    // 使用我们的 kill 发送信号
    let our_result = runner.run_our(&["-s", signal, &pid_str]);

    // 使用系统 kill 发送信号
    let system_result = runner
        .run_system(&["-s", signal, &pid_str])
        .expect("系统 kill 命令执行失败");

    // 记录测试日志
    log_permission_test_result(
        log_name,
        test_name,
        &PermissionTestResult {
            signal,
            pid,
            our_exit_code: our_result.exit_code,
            our_stderr: &our_result.stderr,
            system_exit_code: system_result.exit_code,
            system_stderr: &system_result.stderr,
        },
    );

    // 对比退出码（应该都是非零，表示失败）
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "权限错误退出码应该一致: our={}, system={}",
        our_result.exit_code, system_result.exit_code
    );

    // 验证确实是失败的
    assert_ne!(our_result.exit_code, 0, "向无权限进程发送信号应该失败");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kill_filter_rules_not_empty() {
        let rules = KillFilterRules::all();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 3);
    }

    #[test]
    fn test_kill_filter_rules_order() {
        let rules = KillFilterRules::all();
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        // 验证规则顺序：pid, spaces, trim
        assert_eq!(names, vec!["pid", "spaces", "trim"]);
    }

    #[test]
    fn test_pid_rule_filters_digits() {
        let rule = KillFilterRules::pid_rule();
        assert_eq!(rule.apply("PID: 1234"), "PID: <PID>");
        assert_eq!(rule.apply("kill 5678 9012"), "kill <PID> <PID>");
    }

    #[test]
    fn test_space_rule_normalizes() {
        let rule = KillFilterRules::space_rule();
        assert_eq!(rule.apply("a    b  c"), "a b c");
    }

    #[test]
    fn test_trim_rule_removes_whitespace() {
        let rule = KillFilterRules::trim_rule();
        assert_eq!(rule.apply("  hello  "), "hello");
        assert_eq!(rule.apply("  line1\n  line2  "), "line1\nline2");
    }

    #[test]
    fn test_program_path_rule() {
        let rule = KillFilterRules::program_path_rule();
        assert_eq!(
            rule.apply("/usr/bin/kill: invalid option"),
            "<PROG>: invalid option"
        );
        assert_eq!(
            rule.apply("/home/user/target/debug/kill: error"),
            "<PROG>: error"
        );
    }

    #[test]
    fn test_error_rules_not_empty() {
        let rules = KillFilterRules::error_rules();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 1);
    }

    #[test]
    fn test_filter_idempotence() {
        // 属性测试：过滤应该是幂等的
        let rules = KillFilterRules::all();
        let input = "kill 1234 5678";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤应该是幂等的");
    }

    #[test]
    fn test_filter_preserves_line_count() {
        // 属性测试：过滤后行数应该保持不变
        let rules = KillFilterRules::all();
        let input = "HUP INT QUIT ILL TRAP ABRT BUS FPE\nKILL USR1 SEGV USR2 PIPE ALRM TERM STKFLT";
        let filtered = FilterRules::apply_all(&rules, input);
        assert_eq!(
            input.lines().count(),
            filtered.lines().count(),
            "过滤后行数应该保持不变"
        );
    }

    #[test]
    fn test_filter_replaces_all_pids() {
        // 属性测试：过滤后不应包含原始 PID
        let rules = KillFilterRules::all();
        let input = "sending signal to 1234 and 5678";
        let filtered = FilterRules::apply_all(&rules, input);
        // 检查原始 PID 不再存在
        assert!(!filtered.contains("1234"), "原始 PID 应该被替换");
        assert!(!filtered.contains("5678"), "原始 PID 应该被替换");
    }

    #[test]
    fn test_comparator_creation() {
        let comparator = create_kill_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 3);
    }

    #[test]
    fn test_error_comparator_creation() {
        let comparator = create_kill_error_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 1);
    }

    #[test]
    fn test_runner_creation() {
        let runner = get_kill_runner();
        assert_eq!(runner.binary_name, "kill");
    }

    #[test]
    fn test_has_system_kill() {
        // 仅验证函数可调用，不验证具体返回值（取决于系统环境）
        let _ = has_system_kill();
    }

    #[test]
    fn test_combined_filter_output() {
        // 测试组合过滤效果
        let rules = KillFilterRules::all();
        let input = "  sending signal to PID 12345  ";
        let filtered = FilterRules::apply_all(&rules, input);
        // 验证结构保持，PID 被替换，空白被处理
        assert!(filtered.contains("sending"));
        assert!(filtered.contains("signal"));
        assert!(filtered.contains("<PID>"));
        assert!(!filtered.starts_with(' '));
        assert!(!filtered.ends_with(' '));
    }
}
