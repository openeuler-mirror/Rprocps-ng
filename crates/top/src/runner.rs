//! 主运行逻辑协调
//!
//! 本模块负责协调 top 命令的主执行逻辑，包括：
//! - 批处理模式：非交互式输出，适用于脚本处理
//! - 交互模式：TUI 界面，支持实时刷新和用户交互
//!
//! # 示例
//!
//! ```rust,no_run
//! use top::config::Config;
//! use top::runner::Runner;
//!
//! let config = Config::default();
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

use std::io::{self, Write};
use std::time::Duration;

use crate::collector::SystemCollector;
use crate::config::Config;
use crate::error::TopError;
use crate::formatter::TopFormatter;
use crate::input::{InputAction, InputHandler};
use crate::types::{ProcessInfo, RunMode, SortKey};
use crate::ui::TopUI;

/// Top 运行器
///
/// 协调数据采集、格式化和输出的主要组件。
/// 支持批处理模式和交互模式两种运行方式。
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 系统数据采集器
    collector: SystemCollector,
    /// 输出格式化器
    formatter: TopFormatter,
}

impl Runner {
    /// 创建运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::config::Config;
    /// use top::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
    pub fn new(config: Config) -> Self {
        let width = config.width.unwrap_or_else(|| {
            if config.mode == crate::types::RunMode::Batch {
                std::env::var("COLUMNS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(512)
            } else {
                80
            }
        });
        let interactive = config.mode == RunMode::Interactive;
        let formatter = TopFormatter::new(width, config.summary_mem_scale, config.task_mem_scale, interactive);

        Self {
            config,
            collector: SystemCollector::new(),
            formatter,
        }
    }

    /// 执行主逻辑
    ///
    /// 根据配置的运行模式执行相应的逻辑。
    ///
    /// # 返回值
    ///
    /// * `0` - 成功
    /// * `1` - 发生错误
    pub fn run(&mut self) -> i32 {
        // 先进行一次预采集（priming read）并休眠 200ms
        // procps-ng 原生行为：无论批处理还是交互模式，第一帧的 %CPU 数据都不是自系统启动以来的平均值，
        // 而是基于这 200ms 窗口期的真实瞬时增量。这样能避免长寿进程积累的巨大 CPU 时间导致排序失真。
        self.collector.clear_cache();
        let _ = self.collector.collect_summary();
        let _ = self.collector.collect_processes(&self.config);
        std::thread::sleep(std::time::Duration::from_millis(200));

        let result = match self.config.mode {
            RunMode::Interactive => self.run_interactive(),
            RunMode::Batch => self.run_batch(),
        };

        match result {
            Ok(_) => 0,
            Err(e) => {
                eprintln!("top: {}", e);
                e.exit_code()
            }
        }
    }

    /// 交互模式主循环
    fn run_interactive(&mut self) -> Result<(), TopError> {
        // 创建 UI 和输入处理器
        let mut ui = TopUI::new(TopFormatter::new(
            self.config.width.unwrap_or(80),
            self.config.summary_mem_scale,
            self.config.task_mem_scale,
            true,
        ))?;
        let input_handler = InputHandler::new(self.config.secure_mode);

        // 初始化终端
        ui.init()?;

        // 主循环
        let result = self.main_loop(&mut ui, &input_handler);

        // 清理终端（无论是否出错都要执行）
        let _ = ui.cleanup();

        result
    }

    /// 交互模式主循环实现
    ///
    /// # 参数
    ///
    /// * `ui` - 用户界面
    /// * `input_handler` - 输入处理器
    fn main_loop(&mut self, ui: &mut TopUI, input_handler: &InputHandler) -> Result<(), TopError> {
        let mut iterations: u64 = 0;
        let max_iterations = self.config.iterations;

        loop {
            // 检查是否达到最大迭代次数
            if let Some(max) = max_iterations {
                if iterations >= max {
                    break;
                }
            }

            // 开始新的采集周期，清理缓存
            self.collector.clear_cache();

            // 采集系统摘要
            let summary = self.collector.collect_summary()?;

            // 采集进程列表
            let mut processes = self.collector.collect_processes(&self.config)?;

            // 过滤和排序
            processes = self.filter_processes(processes);

            // 过滤空闲进程（如果配置了）
            if !self.config.show_idle {
                processes.retain(|p| p.cpu_percent > 0.0 || p.state == 'R');
            }

            self.sort_processes(&mut processes);

            // 处理窗口大小调整
            ui.handle_resize()?;

            // 渲染界面
            if let Err(e) = ui.render(&summary, &processes, &self.config) {
                return Err(e);
            }

            iterations += 1;

            // 等待输入或超时
            let delay = Duration::from_secs_f64(self.config.delay);
            match input_handler.poll(delay)? {
                Some(action) => {
                    if self.handle_action(action, ui, &processes)? {
                        // 返回 true 表示退出
                        break;
                    }
                }
                None => {
                    // 超时，继续下一次刷新
                }
            }
        }

        Ok(())
    }

    /// 处理输入动作
    ///
    /// # 参数
    ///
    /// * `action` - 输入动作
    /// * `ui` - 用户界面
    /// * `processes` - 当前进程列表（用于获取默认 PID）
    ///
    /// # 返回值
    ///
    /// * `Ok(true)` - 应该退出
    /// * `Ok(false)` - 继续运行
    fn handle_action(
        &mut self,
        action: InputAction,
        ui: &mut TopUI,
        processes: &[ProcessInfo],
    ) -> Result<bool, TopError> {
        match action {
            InputAction::None => {}
            InputAction::Quit => return Ok(true),
            InputAction::Refresh => {
                // 立即刷新，不做任何事情，让主循环继续
            }
            InputAction::ShowHelp => {
                ui.show_help()?;
            }
            InputAction::ChangeSort(sort_key) => {
                self.config.sort_key = sort_key;
                self.config.sort_descending = true;
            }
            InputAction::ToggleCmdline => {
                self.config.show_cmdline = !self.config.show_cmdline;
            }
            InputAction::ToggleIdle => {
                self.config.show_idle = !self.config.show_idle;
            }
            InputAction::PromptDelay => {
                if !self.config.secure_mode {
                    let input = ui.prompt("Change delay from 3.0 to: ")?;
                    if let Ok(delay) = input.trim().parse::<f64>() {
                        if delay >= 0.0 {
                            self.config.delay = delay;
                        }
                    }
                }
            }
            InputAction::PromptUser => {
                let input = ui.prompt("Which user (blank for all): ")?;
                let trimmed = input.trim();
                if trimmed.is_empty() {
                    self.config.user_filter = None;
                } else {
                    self.config.user_filter = Some(trimmed.to_string());
                }
            }
            InputAction::PromptKill => {
                if !self.config.secure_mode {
                    // 获取默认 PID（第一个进程）
                    let default_pid = processes.first().map(|p| p.pid).unwrap_or(0);
                    let prompt = format!("PID to signal/kill [default pid = {}]: ", default_pid);
                    let pid_input = ui.prompt(&prompt)?;
                    let pid = if pid_input.trim().is_empty() {
                        default_pid
                    } else {
                        match pid_input.trim().parse::<i32>() {
                            Ok(p) => p,
                            Err(_) => {
                                ui.show_message("Invalid PID")?;
                                return Ok(false);
                            }
                        }
                    };

                    if pid > 0 {
                        let signal_input = ui.prompt("Send signal [15/sigterm]: ")?;
                        let signal = if signal_input.trim().is_empty() {
                            15 // SIGTERM
                        } else {
                            match Self::parse_signal(&signal_input) {
                                Some(s) => s,
                                None => {
                                    ui.show_message("Invalid signal")?;
                                    return Ok(false);
                                }
                            }
                        };

                        match self.kill_process(pid, signal) {
                            Ok(_) => {
                                ui.show_message(&format!("Signal {} sent to PID {}", signal, pid))?;
                            }
                            Err(e) => {
                                ui.show_message(&format!("Failed to send signal: {}", e))?;
                            }
                        }
                    }
                }
            }
            InputAction::PromptRenice => {
                if !self.config.secure_mode {
                    // 获取默认 PID（第一个进程）
                    let default_pid = processes.first().map(|p| p.pid).unwrap_or(0);
                    let prompt = format!("PID to renice [default pid = {}]: ", default_pid);
                    let pid_input = ui.prompt(&prompt)?;
                    let pid = if pid_input.trim().is_empty() {
                        default_pid
                    } else {
                        match pid_input.trim().parse::<i32>() {
                            Ok(p) => p,
                            Err(_) => {
                                ui.show_message("Invalid PID")?;
                                return Ok(false);
                            }
                        }
                    };

                    if pid > 0 {
                        let nice_input = ui.prompt("Renice PID to value: ")?;
                        match nice_input.trim().parse::<i32>() {
                            Ok(nice) if (-20..=19).contains(&nice) => {
                                match self.renice_process(pid, nice) {
                                    Ok(_) => {
                                        ui.show_message(&format!(
                                            "PID {} reniced to {}",
                                            pid, nice
                                        ))?;
                                    }
                                    Err(e) => {
                                        ui.show_message(&format!("Failed to renice: {}", e))?;
                                    }
                                }
                            }
                            Ok(_) => {
                                ui.show_message("Nice value must be between -20 and 19")?;
                            }
                            Err(_) => {
                                ui.show_message("Invalid nice value")?;
                            }
                        }
                    }
                }
            }
            InputAction::ChangeDelay(delay) => {
                if !self.config.secure_mode && delay >= 0.0 {
                    self.config.delay = delay;
                }
            }
            InputAction::FilterUser(user) => {
                if user.is_empty() {
                    self.config.user_filter = None;
                } else {
                    self.config.user_filter = Some(user);
                }
            }
            InputAction::KillProcess(pid, signal) => {
                if !self.config.secure_mode {
                    let _ = self.kill_process(pid, signal);
                }
            }
            InputAction::ReniceProcess(pid, nice) => {
                if !self.config.secure_mode {
                    let _ = self.renice_process(pid, nice);
                }
            }
        }

        Ok(false)
    }

    /// 解析信号名称或数字
    ///
    /// # 参数
    ///
    /// * `input` - 信号输入（数字或名称）
    ///
    /// # 返回值
    ///
    /// 信号编号，如果无效则返回 None
    fn parse_signal(input: &str) -> Option<i32> {
        let input = input.trim().to_uppercase();

        // 尝试解析为数字
        if let Ok(num) = input.parse::<i32>() {
            if (1..=64).contains(&num) {
                return Some(num);
            }
            return None;
        }

        // 解析信号名称
        let name = input.strip_prefix("SIG").unwrap_or(&input);
        match name {
            "HUP" => Some(1),
            "INT" => Some(2),
            "QUIT" => Some(3),
            "ILL" => Some(4),
            "TRAP" => Some(5),
            "ABRT" | "IOT" => Some(6),
            "BUS" => Some(7),
            "FPE" => Some(8),
            "KILL" => Some(9),
            "USR1" => Some(10),
            "SEGV" => Some(11),
            "USR2" => Some(12),
            "PIPE" => Some(13),
            "ALRM" => Some(14),
            "TERM" => Some(15),
            "STKFLT" => Some(16),
            "CHLD" | "CLD" => Some(17),
            "CONT" => Some(18),
            "STOP" => Some(19),
            "TSTP" => Some(20),
            "TTIN" => Some(21),
            "TTOU" => Some(22),
            "URG" => Some(23),
            "XCPU" => Some(24),
            "XFSZ" => Some(25),
            "VTALRM" => Some(26),
            "PROF" => Some(27),
            "WINCH" => Some(28),
            "IO" | "POLL" => Some(29),
            "PWR" => Some(30),
            "SYS" => Some(31),
            _ => None,
        }
    }

    /// 向进程发送信号
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    /// * `signal` - 信号编号
    ///
    /// # 返回值
    ///
    /// 成功返回 Ok(())，失败返回错误
    pub fn kill_process(&self, pid: i32, signal: i32) -> Result<(), TopError> {
        // 安全模式检查
        if self.config.secure_mode {
            return Err(TopError::InvalidOption(
                "kill disabled in secure mode".to_string(),
            ));
        }

        // 使用 libc::kill 发送信号
        let result = unsafe { libc::kill(pid, signal) };

        if result == 0 {
            Ok(())
        } else {
            let errno = std::io::Error::last_os_error();
            Err(TopError::Io(errno))
        }
    }

    /// 调整进程优先级
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID
    /// * `nice` - 新的 nice 值 (-20 到 19)
    ///
    /// # 返回值
    ///
    /// 成功返回 Ok(())，失败返回错误
    pub fn renice_process(&self, pid: i32, nice: i32) -> Result<(), TopError> {
        // 安全模式检查
        if self.config.secure_mode {
            return Err(TopError::InvalidOption(
                "renice disabled in secure mode".to_string(),
            ));
        }

        // 验证 nice 值范围
        if !(-20..=19).contains(&nice) {
            return Err(TopError::InvalidOption(format!(
                "nice value {} out of range (-20 to 19)",
                nice
            )));
        }

        // 使用 libc::setpriority 设置优先级
        // PRIO_PROCESS = 0
        let result = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as u32, nice) };

        if result == 0 {
            Ok(())
        } else {
            let errno = std::io::Error::last_os_error();
            Err(TopError::Io(errno))
        }
    }

    /// 批处理模式
    ///
    /// 以非交互方式输出进程信息，适用于脚本处理。
    fn run_batch(&mut self) -> Result<(), TopError> {
        let iterations = self.config.iterations.unwrap_or(1);
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        for i in 0..iterations {
            // 开始新的采集周期，清理缓存
            self.collector.clear_cache();

            // 采集系统摘要
            let summary = self.collector.collect_summary()?;

            // 采集进程列表
            let mut processes = self.collector.collect_processes(&self.config)?;

            // 过滤和排序
            processes = self.filter_processes(processes);
            self.sort_processes(&mut processes);

            // 输出系统摘要
            for line in self.formatter.format_summary(&summary, &self.config) {
                if let Err(e) = writeln!(writer, "{}", line) {
                    if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                    return Err(e.into());
                }
            }
            if let Err(e) = writeln!(writer) {
                if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                return Err(e.into());
            }

            // 输出进程列表标题
            if let Err(e) = writeln!(writer, "{}", self.formatter.format_header(
                self.config.show_container_id,
                self.config.show_pod_name,
                self.config.show_namespace
            )) {
                if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                return Err(e.into());
            }

            // 输出进程列表
            let mut buffer = String::with_capacity(120);
            for process in &processes {
                buffer.clear();
                self.formatter.format_process(
                    process,
                    self.config.show_cmdline,
                    self.config.show_container_id,
                    self.config.show_pod_name,
                    self.config.show_namespace,
                    &mut buffer,
                );
                if let Err(e) = writeln!(writer, "{}", buffer) {
                    if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                    return Err(e.into());
                }
            }

            // 如果有多次迭代且不是最后一次，等待指定间隔
            if i + 1 < iterations {
                if let Err(e) = writeln!(writer) {
                    if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                    return Err(e.into());
                }
                if let Err(e) = writer.flush() {
                    if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
                    return Err(e.into());
                }
                std::thread::sleep(std::time::Duration::from_secs_f64(self.config.delay));
            }
        }

        if let Err(e) = writer.flush() {
            if e.kind() == std::io::ErrorKind::BrokenPipe { return Ok(()); }
            return Err(e.into());
        }
        Ok(())
    }

    /// 排序进程列表
    ///
    /// 根据配置的排序键对进程列表进行排序。
    ///
    /// # 参数
    ///
    /// * `processes` - 要排序的进程列表
    pub fn sort_processes(&self, processes: &mut [ProcessInfo]) {
        let sort_key = self.config.sort_key;
        let descending = self.config.sort_descending;

        processes.sort_by(|a, b| {
            let cmp = match sort_key {
                SortKey::Pid => a.pid.cmp(&b.pid),
                SortKey::User => a.user.cmp(&b.user),
                SortKey::Priority => a.priority.cmp(&b.priority),
                SortKey::Nice => a.nice.cmp(&b.nice),
                SortKey::Virt => a.virt.cmp(&b.virt),
                SortKey::Res => a.res.cmp(&b.res),
                SortKey::Shr => a.shr.cmp(&b.shr),
                SortKey::State => a.state.cmp(&b.state),
                SortKey::Cpu => a
                    .cpu_percent
                    .partial_cmp(&b.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Mem => a
                    .mem_percent
                    .partial_cmp(&b.mem_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Time => a.time.cmp(&b.time),
                SortKey::Command => a.command.cmp(&b.command),
                SortKey::ContainerId => a.container_id.cmp(&b.container_id),
                SortKey::PodName => a.pod_name.cmp(&b.pod_name),
            };

            let final_cmp = if descending {
                cmp.reverse()
            } else {
                cmp
            };

            // 原生 top 在主要排序键相同时，默认退化为按 PID 升序排列
            if final_cmp == std::cmp::Ordering::Equal {
                if sort_key != SortKey::Pid {
                    a.pid.cmp(&b.pid)
                } else {
                    std::cmp::Ordering::Equal
                }
            } else {
                final_cmp
            }
        });
    }

    /// 过滤进程列表
    ///
    /// 根据配置的过滤条件筛选进程。
    ///
    /// # 参数
    ///
    /// * `processes` - 要过滤的进程列表
    ///
    /// # 返回值
    ///
    /// 过滤后的进程列表
    pub fn filter_processes(&self, processes: Vec<ProcessInfo>) -> Vec<ProcessInfo> {
        processes
            .into_iter()
            .filter(|p| {
                // PID 过滤（已在 collector 中处理，这里作为双重检查）
                if !self.config.pids.is_empty() && !self.config.pids.contains(&p.pid) {
                    return false;
                }

                // 用户过滤（有效 UID）
                if let Some(ref user) = self.config.user_filter {
                    if p.user != *user {
                        return false;
                    }
                }

                // 用户过滤（任意 UID）
                // 注意：any_user_filter 需要检查所有 UID（real、effective、saved、filesystem）
                // 目前 ProcessInfo 只有 user（来自 euid），所以这里简化处理
                if let Some(ref user) = self.config.any_user_filter {
                    if p.user != *user {
                        return false;
                    }
                }

                true
            })
            .collect()
    }

    /// 获取配置引用
    ///
    /// 用于测试和调试
    #[cfg(test)]
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 获取格式化器引用
    ///
    /// 用于测试和调试
    #[cfg(test)]
    pub fn formatter(&self) -> &TopFormatter {
        &self.formatter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::TopError;
    use crate::types::MemoryScale;
    use std::time::Duration;

    // ==================== 辅助函数 ====================

    fn create_test_config() -> Config {
        Config::default()
    }

    fn create_test_process(pid: i32, user: &str, cpu: f64, mem: f64) -> ProcessInfo {
        ProcessInfo {
            pid,
            user: user.to_string(),
            priority: 20,
            nice: 0,
            virt: 1024 * 1024,
            res: 512 * 1024,
            shr: 256 * 1024,
            state: 'S',
            cpu_percent: cpu,
            mem_percent: mem,
            time: Duration::from_secs(100),
            command: format!("process_{}", pid),
            cmdline: vec![format!("process_{}", pid), "arg1".to_string()],
            container_id: None,
            pod_name: None,
            namespace: None,
        }
    }

    fn create_test_processes() -> Vec<ProcessInfo> {
        vec![
            create_test_process(100, "root", 10.0, 5.0),
            create_test_process(200, "user1", 20.0, 10.0),
            create_test_process(300, "user2", 5.0, 15.0),
            create_test_process(400, "root", 15.0, 8.0),
            create_test_process(500, "user1", 25.0, 3.0),
        ]
    }

    // ==================== Runner 创建测试 ====================

    #[test]
    fn test_runner_new() {
        let config = create_test_config();
        let runner = Runner::new(config);
        assert_eq!(runner.config().mode, RunMode::Interactive);
    }

    #[test]
    fn test_runner_new_with_batch_mode() {
        let mut config = create_test_config();
        config.mode = RunMode::Batch;
        let runner = Runner::new(config);
        assert_eq!(runner.config().mode, RunMode::Batch);
    }

    #[test]
    fn test_runner_new_with_custom_width() {
        let mut config = create_test_config();
        config.width = Some(120);
        let runner = Runner::new(config);
        assert_eq!(runner.formatter().width(), 120);
    }

    #[test]
    fn test_runner_new_with_default_width() {
        let config = create_test_config();
        let runner = Runner::new(config);
        assert_eq!(runner.formatter().width(), 80);
    }

    #[test]
    fn test_runner_new_with_memory_scales() {
        let mut config = create_test_config();
        config.summary_mem_scale = MemoryScale::Gibibytes;
        config.task_mem_scale = MemoryScale::Mebibytes;
        let _runner = Runner::new(config);
        // 验证创建成功即可
    }

    // ==================== sort_processes() 测试 ====================

    #[test]
    fn test_sort_processes_by_cpu_descending() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 默认按 CPU 降序排序
        assert_eq!(processes[0].pid, 500); // 25.0%
        assert_eq!(processes[1].pid, 200); // 20.0%
        assert_eq!(processes[2].pid, 400); // 15.0%
        assert_eq!(processes[3].pid, 100); // 10.0%
        assert_eq!(processes[4].pid, 300); // 5.0%
    }

    #[test]
    fn test_sort_processes_by_cpu_ascending() {
        let mut config = create_test_config();
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // CPU 升序排序
        assert_eq!(processes[0].pid, 300); // 5.0%
        assert_eq!(processes[4].pid, 500); // 25.0%
    }

    #[test]
    fn test_sort_processes_by_mem() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Mem;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按内存降序排序
        assert_eq!(processes[0].pid, 300); // 15.0%
        assert_eq!(processes[1].pid, 200); // 10.0%
        assert_eq!(processes[2].pid, 400); // 8.0%
        assert_eq!(processes[3].pid, 100); // 5.0%
        assert_eq!(processes[4].pid, 500); // 3.0%
    }

    #[test]
    fn test_sort_processes_by_pid() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Pid;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按 PID 升序排序
        assert_eq!(processes[0].pid, 100);
        assert_eq!(processes[1].pid, 200);
        assert_eq!(processes[2].pid, 300);
        assert_eq!(processes[3].pid, 400);
        assert_eq!(processes[4].pid, 500);
    }

    #[test]
    fn test_sort_processes_by_pid_descending() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Pid;
        config.sort_descending = true;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按 PID 降序排序
        assert_eq!(processes[0].pid, 500);
        assert_eq!(processes[4].pid, 100);
    }

    #[test]
    fn test_sort_processes_by_user() {
        let mut config = create_test_config();
        config.sort_key = SortKey::User;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按用户名升序排序
        assert!(processes[0].user == "root" || processes[1].user == "root");
        assert!(processes[3].user == "user1" || processes[4].user == "user1");
    }

    #[test]
    fn test_sort_processes_by_command() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Command;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按命令名升序排序
        assert_eq!(processes[0].command, "process_100");
        assert_eq!(processes[4].command, "process_500");
    }

    #[test]
    fn test_sort_processes_by_time() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Time;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                time: Duration::from_secs(100),
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                time: Duration::from_secs(300),
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                time: Duration::from_secs(200),
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按时间降序排序
        assert_eq!(processes[0].pid, 2); // 300s
        assert_eq!(processes[1].pid, 3); // 200s
        assert_eq!(processes[2].pid, 1); // 100s
    }

    #[test]
    fn test_sort_processes_by_virt() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Virt;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                virt: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                virt: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                virt: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按虚拟内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_res() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Res;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                res: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                res: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                res: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按常驻内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_shr() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Shr;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                shr: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                shr: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                shr: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按共享内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_priority() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Priority;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                priority: 20,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                priority: 10,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                priority: 30,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按优先级降序排序
        assert_eq!(processes[0].pid, 3); // 30
        assert_eq!(processes[1].pid, 1); // 20
        assert_eq!(processes[2].pid, 2); // 10
    }

    #[test]
    fn test_sort_processes_by_nice() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Nice;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                nice: 0,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                nice: -10,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                nice: 10,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按 nice 值降序排序
        assert_eq!(processes[0].pid, 3); // 10
        assert_eq!(processes[1].pid, 1); // 0
        assert_eq!(processes[2].pid, 2); // -10
    }

    #[test]
    fn test_sort_processes_by_state() {
        let mut config = create_test_config();
        config.sort_key = SortKey::State;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                state: 'S',
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                state: 'R',
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                state: 'Z',
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按状态降序排序
        assert_eq!(processes[0].state, 'Z');
        assert_eq!(processes[1].state, 'S');
        assert_eq!(processes[2].state, 'R');
    }

    #[test]
    fn test_sort_processes_empty_list() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes: Vec<ProcessInfo> = vec![];

        runner.sort_processes(&mut processes);

        assert!(processes.is_empty());
    }

    #[test]
    fn test_sort_processes_single_element() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes = vec![create_test_process(100, "user", 10.0, 5.0)];

        runner.sort_processes(&mut processes);

        assert_eq!(processes.len(), 1);
        assert_eq!(processes[0].pid, 100);
    }

    // ==================== filter_processes() 测试 ====================

    #[test]
    fn test_filter_processes_no_filter() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 5);
    }

    #[test]
    fn test_filter_processes_by_user() {
        let mut config = create_test_config();
        config.user_filter = Some("root".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "root"));
    }

    #[test]
    fn test_filter_processes_by_user_no_match() {
        let mut config = create_test_config();
        config.user_filter = Some("nonexistent".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    #[test]
    fn test_filter_processes_by_any_user() {
        let mut config = create_test_config();
        config.any_user_filter = Some("user1".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "user1"));
    }

    #[test]
    fn test_filter_processes_by_pid() {
        let mut config = create_test_config();
        config.pids = vec![100, 300];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().any(|p| p.pid == 100));
        assert!(filtered.iter().any(|p| p.pid == 300));
    }

    #[test]
    fn test_filter_processes_by_pid_no_match() {
        let mut config = create_test_config();
        config.pids = vec![999, 888];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    #[test]
    fn test_filter_processes_combined_filters() {
        let mut config = create_test_config();
        config.user_filter = Some("root".to_string());
        config.pids = vec![100, 200, 400];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        // 只有 PID 100 和 400 是 root 用户且在 PID 列表中
        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "root"));
        assert!(filtered.iter().any(|p| p.pid == 100));
        assert!(filtered.iter().any(|p| p.pid == 400));
    }

    #[test]
    fn test_filter_processes_empty_list() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let processes: Vec<ProcessInfo> = vec![];

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    // ==================== run() 方法测试 ====================

    // 注意：交互模式测试需要真实终端环境，无法在单元测试中运行
    // 以下测试验证交互模式的配置和初始化逻辑

    #[test]
    fn test_runner_interactive_mode_config() {
        let config = create_test_config();
        let runner = Runner::new(config);
        assert_eq!(runner.config().mode, RunMode::Interactive);
    }

    // ==================== 配置验证测试 ====================

    #[test]
    fn test_runner_config_preserved() {
        let mut config = create_test_config();
        config.delay = 5.0;
        config.iterations = Some(10);
        config.show_cmdline = true;
        config.secure_mode = true;

        let runner = Runner::new(config);

        assert_eq!(runner.config().delay, 5.0);
        assert_eq!(runner.config().iterations, Some(10));
        assert!(runner.config().show_cmdline);
        assert!(runner.config().secure_mode);
    }

    #[test]
    fn test_runner_sort_key_preserved() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Mem;
        config.sort_descending = false;

        let runner = Runner::new(config);

        assert_eq!(runner.config().sort_key, SortKey::Mem);
        assert!(!runner.config().sort_descending);
    }

    // ==================== parse_signal() 测试 ====================

    #[test]
    fn test_parse_signal_number() {
        assert_eq!(Runner::parse_signal("9"), Some(9));
        assert_eq!(Runner::parse_signal("15"), Some(15));
        assert_eq!(Runner::parse_signal("1"), Some(1));
        assert_eq!(Runner::parse_signal("64"), Some(64));
    }

    #[test]
    fn test_parse_signal_number_out_of_range() {
        assert_eq!(Runner::parse_signal("0"), None);
        assert_eq!(Runner::parse_signal("65"), None);
        assert_eq!(Runner::parse_signal("-1"), None);
    }

    #[test]
    fn test_parse_signal_name_with_sig_prefix() {
        assert_eq!(Runner::parse_signal("SIGTERM"), Some(15));
        assert_eq!(Runner::parse_signal("SIGKILL"), Some(9));
        assert_eq!(Runner::parse_signal("SIGHUP"), Some(1));
        assert_eq!(Runner::parse_signal("SIGINT"), Some(2));
    }

    #[test]
    fn test_parse_signal_name_without_sig_prefix() {
        assert_eq!(Runner::parse_signal("TERM"), Some(15));
        assert_eq!(Runner::parse_signal("KILL"), Some(9));
        assert_eq!(Runner::parse_signal("HUP"), Some(1));
        assert_eq!(Runner::parse_signal("INT"), Some(2));
    }

    #[test]
    fn test_parse_signal_case_insensitive() {
        assert_eq!(Runner::parse_signal("term"), Some(15));
        assert_eq!(Runner::parse_signal("sigterm"), Some(15));
        assert_eq!(Runner::parse_signal("Term"), Some(15));
        assert_eq!(Runner::parse_signal("SigTerm"), Some(15));
    }

    #[test]
    fn test_parse_signal_all_standard_signals() {
        assert_eq!(Runner::parse_signal("HUP"), Some(1));
        assert_eq!(Runner::parse_signal("INT"), Some(2));
        assert_eq!(Runner::parse_signal("QUIT"), Some(3));
        assert_eq!(Runner::parse_signal("ILL"), Some(4));
        assert_eq!(Runner::parse_signal("TRAP"), Some(5));
        assert_eq!(Runner::parse_signal("ABRT"), Some(6));
        assert_eq!(Runner::parse_signal("IOT"), Some(6));
        assert_eq!(Runner::parse_signal("BUS"), Some(7));
        assert_eq!(Runner::parse_signal("FPE"), Some(8));
        assert_eq!(Runner::parse_signal("KILL"), Some(9));
        assert_eq!(Runner::parse_signal("USR1"), Some(10));
        assert_eq!(Runner::parse_signal("SEGV"), Some(11));
        assert_eq!(Runner::parse_signal("USR2"), Some(12));
        assert_eq!(Runner::parse_signal("PIPE"), Some(13));
        assert_eq!(Runner::parse_signal("ALRM"), Some(14));
        assert_eq!(Runner::parse_signal("TERM"), Some(15));
        assert_eq!(Runner::parse_signal("STKFLT"), Some(16));
        assert_eq!(Runner::parse_signal("CHLD"), Some(17));
        assert_eq!(Runner::parse_signal("CLD"), Some(17));
        assert_eq!(Runner::parse_signal("CONT"), Some(18));
        assert_eq!(Runner::parse_signal("STOP"), Some(19));
        assert_eq!(Runner::parse_signal("TSTP"), Some(20));
        assert_eq!(Runner::parse_signal("TTIN"), Some(21));
        assert_eq!(Runner::parse_signal("TTOU"), Some(22));
        assert_eq!(Runner::parse_signal("URG"), Some(23));
        assert_eq!(Runner::parse_signal("XCPU"), Some(24));
        assert_eq!(Runner::parse_signal("XFSZ"), Some(25));
        assert_eq!(Runner::parse_signal("VTALRM"), Some(26));
        assert_eq!(Runner::parse_signal("PROF"), Some(27));
        assert_eq!(Runner::parse_signal("WINCH"), Some(28));
        assert_eq!(Runner::parse_signal("IO"), Some(29));
        assert_eq!(Runner::parse_signal("POLL"), Some(29));
        assert_eq!(Runner::parse_signal("PWR"), Some(30));
        assert_eq!(Runner::parse_signal("SYS"), Some(31));
    }

    #[test]
    fn test_parse_signal_invalid() {
        assert_eq!(Runner::parse_signal("INVALID"), None);
        assert_eq!(Runner::parse_signal(""), None);
        assert_eq!(Runner::parse_signal("abc"), None);
    }

    #[test]
    fn test_parse_signal_with_whitespace() {
        assert_eq!(Runner::parse_signal("  15  "), Some(15));
        assert_eq!(Runner::parse_signal("  TERM  "), Some(15));
    }

    // ==================== kill_process() 测试 ====================

    #[test]
    fn test_kill_process_secure_mode() {
        let mut config = create_test_config();
        config.secure_mode = true;
        let runner = Runner::new(config);

        let result = runner.kill_process(1, 15);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, TopError::InvalidOption(_)));
    }

    #[test]
    fn test_kill_process_invalid_pid() {
        let config = create_test_config();
        let runner = Runner::new(config);

        // PID -1 会向所有进程发送信号，这通常会失败（权限不足）
        let result = runner.kill_process(-1, 0);
        // 结果取决于权限，但不应该 panic
        let _ = result;
    }

    #[test]
    fn test_kill_process_nonexistent_pid() {
        let config = create_test_config();
        let runner = Runner::new(config);

        // 使用一个不太可能存在的 PID
        let result = runner.kill_process(999999, 0);
        // 应该返回错误（进程不存在）
        assert!(result.is_err());
    }

    // ==================== renice_process() 测试 ====================

    #[test]
    fn test_renice_process_secure_mode() {
        let mut config = create_test_config();
        config.secure_mode = true;
        let runner = Runner::new(config);

        let result = runner.renice_process(1, 10);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, TopError::InvalidOption(_)));
    }

    #[test]
    fn test_renice_process_invalid_nice_value_too_low() {
        let config = create_test_config();
        let runner = Runner::new(config);

        let result = runner.renice_process(1, -21);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, TopError::InvalidOption(_)));
    }

    #[test]
    fn test_renice_process_invalid_nice_value_too_high() {
        let config = create_test_config();
        let runner = Runner::new(config);

        let result = runner.renice_process(1, 20);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, TopError::InvalidOption(_)));
    }

    #[test]
    fn test_renice_process_valid_nice_range() {
        let config = create_test_config();
        let runner = Runner::new(config);

        // 测试边界值（不实际执行，只验证参数检查）
        // 使用不存在的 PID，这样会在 setpriority 调用时失败
        // 但参数验证应该通过
        let result_low = runner.renice_process(999999, -20);
        let result_high = runner.renice_process(999999, 19);
        let result_zero = runner.renice_process(999999, 0);

        // 这些应该因为 PID 不存在而失败，而不是因为 nice 值无效
        assert!(result_low.is_err());
        assert!(result_high.is_err());
        assert!(result_zero.is_err());
    }

    // ==================== 安全模式测试 ====================

    #[test]
    fn test_secure_mode_blocks_kill() {
        let mut config = create_test_config();
        config.secure_mode = true;
        let runner = Runner::new(config);

        let result = runner.kill_process(std::process::id() as i32, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_secure_mode_blocks_renice() {
        let mut config = create_test_config();
        config.secure_mode = true;
        let runner = Runner::new(config);

        let result = runner.renice_process(std::process::id() as i32, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_normal_mode_allows_kill_check() {
        let config = create_test_config();
        let runner = Runner::new(config);

        // 使用信号 0 检查进程是否存在（不实际发送信号）
        let result = runner.kill_process(std::process::id() as i32, 0);
        // 当前进程应该存在，所以应该成功
        assert!(result.is_ok());
    }
}
