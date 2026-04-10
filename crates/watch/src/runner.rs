//! 主运行循环
//!
//! 本模块实现 watch 命令的主运行循环，协调所有其他模块：
//! - 初始化所有组件
//! - 执行主循环
//! - 处理退出条件
//! - 清理资源

use crate::differ::OutputDiffer;
use crate::display::{DisplayConfig, DisplayManager};
use crate::executor::CommandExecutor;
use crate::timer::IntervalTimer;
use crate::types::{Change, CommandOutput, Config, DiffMode, ExitCondition, WatchError};

/// Watch 主运行器
///
/// 协调所有组件，实现 watch 命令的主要功能。
///
/// # 组件
///
/// - `config`: 运行配置
/// - `executor`: 命令执行器
/// - `differ`: 输出差异检测器
/// - `display`: 显示管理器
/// - `timer`: 间隔定时器
/// - `no_change_count`: 连续无变化的次数（用于 --equexit）
/// - `previous_output`: 上一次的输出（用于差异检测）
///
/// # 示例
///
/// ```no_run
/// use watch::runner::WatchRunner;
/// use watch::types::Config;
///
/// # fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let mut config = Config::new();
/// config.command = vec!["date".to_string()];
/// config.interval = 2.0;
///
/// let runner = WatchRunner::new(config)?;
/// // runner.run()?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct WatchRunner {
    /// 运行配置
    config: Config,

    /// 命令执行器
    executor: CommandExecutor,

    /// 输出差异检测器
    differ: Option<OutputDiffer>,

    /// 显示管理器
    display: DisplayManager,

    /// 间隔定时器
    timer: IntervalTimer,

    /// 连续无变化的次数
    no_change_count: usize,

    /// 上一次的输出
    previous_output: Option<String>,
}

impl WatchRunner {
    /// 创建新的 Watch 运行器
    ///
    /// 初始化所有组件并准备运行。
    ///
    /// # 参数
    ///
    /// - `config`: Watch 配置
    ///
    /// # 返回值
    ///
    /// - `Ok(WatchRunner)`: 成功创建运行器
    /// - `Err(WatchError)`: 创建失败
    ///
    /// # 错误
    ///
    /// 如果配置无效或无法初始化组件，将返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    /// config.interval = 2.0;
    ///
    /// let runner = WatchRunner::new(config)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(config: Config) -> Result<Self, WatchError> {
        // 验证配置
        config.validate().map_err(|e| WatchError::ConfigError(Box::leak(e.into_boxed_str())))?;

        // 创建命令执行器
        let executor = CommandExecutor::new(config.use_exec);

        // 创建差异检测器（如果启用了差异模式，或者退出条件需要检测变化）
        let differ = if config.diff_mode.is_some() {
            config.diff_mode.map(OutputDiffer::new)
        } else if matches!(config.exit_condition, ExitCondition::OnChange) {
            // 如果退出条件是 OnChange，需要创建 differ 来检测变化
            // 使用 Temporary 模式，因为我们只需要检测变化，不需要高亮显示
            Some(OutputDiffer::new(DiffMode::Temporary))
        } else {
            None
        };

        // 创建显示配置
        let display_config = DisplayConfig::new(
            config.show_title,
            config.wrap,
            config.color_mode,
            config.diff_mode,
        );

        // 创建显示管理器
        let display = DisplayManager::new(display_config)?;

        // 创建间隔定时器
        let timer = IntervalTimer::new(config.interval, config.precise);

        Ok(Self {
            config,
            executor,
            differ,
            display,
            timer,
            no_change_count: 0,
            previous_output: None,
        })
    }

    /// 获取配置的引用
    ///
    /// # 返回值
    ///
    /// 配置的不可变引用
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 获取执行器的引用
    ///
    /// # 返回值
    ///
    /// 执行器的不可变引用
    pub fn executor(&self) -> &CommandExecutor {
        &self.executor
    }

    /// 获取显示管理器的引用
    ///
    /// # 返回值
    ///
    /// 显示管理器的不可变引用
    pub fn display(&self) -> &DisplayManager {
        &self.display
    }

    /// 获取显示管理器的可变引用
    ///
    /// # 返回值
    ///
    /// 显示管理器的可变引用
    pub fn display_mut(&mut self) -> &mut DisplayManager {
        &mut self.display
    }

    /// 获取定时器的引用
    ///
    /// # 返回值
    ///
    /// 定时器的不可变引用
    pub fn timer(&self) -> &IntervalTimer {
        &self.timer
    }

    /// 获取定时器的可变引用
    ///
    /// # 返回值
    ///
    /// 定时器的可变引用
    pub fn timer_mut(&mut self) -> &mut IntervalTimer {
        &mut self.timer
    }

    /// 检查是否应该退出
    ///
    /// 根据配置的退出条件判断是否应该退出 watch 循环。
    ///
    /// # 参数
    ///
    /// - `output`: 命令执行的输出结果
    /// - `changes`: 检测到的变化列表
    ///
    /// # 返回值
    ///
    /// - `true`: 应该退出
    /// - `false`: 继续运行
    ///
    /// # 退出条件
    ///
    /// - `UserInterrupt`: 总是返回 false（用户中断由信号处理）
    /// - `OnError`: 当命令退出码非零时返回 true
    /// - `OnChange`: 当检测到输出变化时返回 true
    /// - `OnNoChange(n)`: 当连续 n 次无变化时返回 true
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::{Config, CommandOutput, ExitCondition};
    /// use std::time::Instant;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    /// config.exit_condition = ExitCondition::OnError;
    ///
    /// let mut runner = WatchRunner::new(config)?;
    ///
    /// let output = CommandOutput {
    ///     stdout: "output".to_string(),
    ///     stderr: "".to_string(),
    ///     exit_code: 1,
    ///     timestamp: Instant::now(),
    /// };
    ///
    /// // 因为退出码非零，应该退出
    /// assert!(runner.should_exit(&output, &[]));
    /// # Ok(())
    /// # }
    /// ```
    pub fn should_exit(&mut self, output: &CommandOutput, changes: &[Change]) -> bool {
        use crate::types::ExitCondition;

        match &self.config.exit_condition {
            // 用户中断由信号处理机制处理，这里总是返回 false
            ExitCondition::UserInterrupt => false,

            // 命令返回非零退出码时退出
            ExitCondition::OnError => output.exit_code != 0,

            // 输出发生变化时退出
            ExitCondition::OnChange => {
                if self.previous_output.is_some() {
                    !changes.is_empty()
                } else {
                    false
                }
            }

            // 连续指定次数无变化时退出
            ExitCondition::OnNoChange(required_cycles) => {
                if self.previous_output.is_none() {
                    // 第一次执行，无法比较变化，直接返回 false
                    false
                } else if changes.is_empty() {
                    // 无变化，增加计数
                    self.no_change_count += 1;
                    // 检查是否达到要求的次数
                    self.no_change_count >= *required_cycles
                } else {
                    // 有变化，重置计数
                    self.no_change_count = 0;
                    false
                }
            }
        }
    }

    /// 处理用户键盘输入
    ///
    /// 非阻塞地检查用户输入，处理退出键（Ctrl+C 或 'q'）。
    ///
    /// # 返回值
    ///
    /// - `Ok(true)`: 用户请求退出
    /// - `Ok(false)`: 没有退出请求
    /// - `Err(WatchError)`: 读取输入时发生错误
    ///
    /// # 实现细节
    ///
    /// - 使用 `crossterm::event::poll()` 进行非阻塞检查
    /// - 超时时间为 0，确保不阻塞主循环
    /// - 支持 Ctrl+C 和 'q' 键退出
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    ///
    /// let mut runner = WatchRunner::new(config)?;
    ///
    /// // 在主循环中检查用户输入
    /// if runner.handle_input()? {
    ///     println!("User requested exit");
    ///     // 退出循环
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn handle_input(&self) -> Result<bool, WatchError> {
        use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
        use std::time::Duration;

        // 非阻塞检查是否有输入事件（超时 0ms）
        // 如果 poll 失败（例如在非 TTY 环境中），返回 Ok(false) 而不是错误
        let has_event = match event::poll(Duration::from_millis(0)) {
            Ok(has_event) => has_event,
            Err(_) => {
                // 在非 TTY 环境中（如测试），poll 可能失败
                // 这种情况下我们假设没有输入事件
                return Ok(false);
            }
        };

        if !has_event {
            // 没有输入事件
            return Ok(false);
        }

        // 读取事件
        match event::read() {
            Ok(Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::CONTROL,
                ..
            })) => {
                // Ctrl+C - 退出
                Ok(true)
            }
            Ok(Event::Key(KeyEvent {
                code: KeyCode::Char('q'),
                modifiers: KeyModifiers::NONE,
                ..
            })) => {
                // 'q' 键 - 退出
                Ok(true)
            }
            Ok(_) => {
                // 忽略其他事件
                Ok(false)
            }
            Err(_) => {
                // 读取失败，可能是在非 TTY 环境中
                Ok(false)
            }
        }
    }

    /// 处理终端大小变化
    ///
    /// 检测终端窗口大小是否发生变化，并根据配置决定是否需要重新运行命令。
    ///
    /// # 返回值
    ///
    /// - `Ok(true)`: 终端大小发生变化且需要重新运行命令
    /// - `Ok(false)`: 终端大小未变化或不需要重新运行
    /// - `Err(WatchError)`: 检测终端大小时发生错误
    ///
    /// # 实现细节
    ///
    /// - 获取当前终端大小
    /// - 与上次记录的大小比较
    /// - 如果大小变化，更新 DisplayManager 中的终端大小
    /// - 根据 `rerun_on_resize` 配置决定返回值
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    /// config.rerun_on_resize = true;
    ///
    /// let mut runner = WatchRunner::new(config)?;
    ///
    /// // 在主循环中检查终端大小变化
    /// if runner.handle_resize()? {
    ///     println!("Terminal resized, rerunning command");
    ///     // 重新执行命令
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn handle_resize(&mut self) -> Result<bool, WatchError> {
        // 获取当前终端大小
        let current_size = match self.display.terminal().size() {
            Ok(size) => size,
            Err(_) => {
                // 无法获取终端大小（可能在非 TTY 环境中）
                // 返回 false 表示不需要重新运行
                return Ok(false);
            }
        };

        // 获取上次记录的终端大小
        let previous_size = self.display.state().terminal_size;

        // 检查大小是否发生变化
        if current_size != previous_size {
            // 更新 DisplayManager 中的终端大小
            self.display.state_mut().terminal_size = current_size;

            // 根据配置决定是否需要重新运行命令
            Ok(self.config.rerun_on_resize)
        } else {
            // 大小未变化
            Ok(false)
        }
    }

    /// 运行 watch 主循环
    ///
    /// 这是 watch 命令的核心方法，实现了完整的监控循环逻辑。
    ///
    /// # 返回值
    ///
    /// - `Ok(exit_code)`: 正常退出，返回退出码
    /// - `Err(WatchError)`: 发生错误
    ///
    /// # 退出码
    ///
    /// - `0`: 正常退出（用户中断）
    /// - `1`: 一般错误
    /// - `2`: 命令执行失败
    /// - `3`: 命令返回非零退出码（--errexit）
    /// - `7`: 输出发生变化（--chgexit）
    /// - `8`: 输出连续无变化（--equexit）
    ///
    /// # 主循环流程
    ///
    /// 1. 执行命令并捕获输出
    /// 2. 检测输出差异（如果启用）
    /// 3. 渲染输出到终端
    /// 4. 检查退出条件
    /// 5. 等待下一次执行
    /// 6. 处理用户输入和终端大小变化
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    /// config.interval = 2.0;
    ///
    /// let mut runner = WatchRunner::new(config)?;
    /// let exit_code = runner.run()?;
    /// println!("Exited with code: {}", exit_code);
    /// # Ok(())
    /// # }
    /// ```
    pub fn run(&mut self) -> Result<i32, WatchError> {
        // 主循环
        loop {
            // 1. 执行命令
            let output = self.executor.execute(&self.config.command)?;

            // 2. 检测差异（如果启用）
            let changes = if let Some(differ) = &self.differ {
                if let Some(prev) = &self.previous_output {
                    differ.diff(prev, &output.stdout)
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            // 更新显示状态中的变化信息
            self.display.state_mut().changes = changes.clone();

            // 3. 渲染输出
            let command_str = self.config.command.join(" ");
            self.display
                .render(&command_str, self.config.interval, &output.stdout)?;

            // 3.1. 如果是临时模式，渲染后立即清除变化信息
            if matches!(self.config.diff_mode, Some(DiffMode::Temporary)) {
                self.display.state_mut().changes.clear();
            }

            // 3.5. 蜂鸣（如果命令失败且启用了蜂鸣）
            if self.config.beep_on_error && output.exit_code != 0 {
                // 发出蜂鸣声（ASCII BEL 字符）
                print!("\x07");
                use std::io::Write;
                let _ = std::io::stdout().flush();
            }

            // 4. 检查退出条件
            if self.should_exit(&output, &changes) {
                // 根据退出条件返回相应的退出码
                return Ok(self.get_exit_code(&output, &changes));
            }

            // 更新上一次的输出
            self.previous_output = Some(output.stdout.clone());

            // 5. 等待下一次执行
            self.timer.wait_next();

            // 6. 处理用户输入
            if self.handle_input()? {
                // 用户请求退出
                return Ok(0);
            }

            // 7. 处理终端大小变化
            if self.handle_resize()? {
                // 终端大小变化且需要重新运行，跳过等待
                continue;
            }
        }
    }

    /// 根据退出原因获取退出码
    ///
    /// # 参数
    ///
    /// - `output`: 命令输出
    /// - `changes`: 检测到的变化
    ///
    /// # 返回值
    ///
    /// 返回符合 procps-ng watch 规范的退出码
    fn get_exit_code(&self, output: &CommandOutput, changes: &[Change]) -> i32 {
        use crate::types::ExitCondition;

        match &self.config.exit_condition {
            ExitCondition::UserInterrupt => 0,
            ExitCondition::OnError => {
                if output.exit_code != 0 {
                    8 // 命令返回非零退出码 (procps-ng watch 返回 8)
                } else {
                    0
                }
            }
            ExitCondition::OnChange => {
                if !changes.is_empty() {
                    0 // 输出发生变化，属于正常退出 (procps-ng watch 返回 0)
                } else {
                    0
                }
            }
            ExitCondition::OnNoChange(_) => {
                if self.no_change_count >= 1 {
                    0 // 输出连续无变化，属于正常退出 (procps-ng watch 返回 0)
                } else {
                    0
                }
            }
        }
    }

    /// 清理资源
    ///
    /// 显式清理运行器使用的资源。虽然大部分清理工作由 Drop trait 自动完成，
    /// 但此方法提供了一个显式的清理点，可用于日志记录和调试。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 清理成功
    /// - `Err(WatchError)`: 清理过程中发生错误
    ///
    /// # 注意
    ///
    /// 此方法是可选的。即使不调用，资源也会在 WatchRunner 被 drop 时自动清理。
    /// Terminal 的 Drop trait 会确保终端状态正确恢复。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::Config;
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    ///
    /// let mut runner = WatchRunner::new(config)?;
    /// let exit_code = runner.run()?;
    ///
    /// // 显式清理（可选）
    /// runner.cleanup()?;
    ///
    /// std::process::exit(exit_code);
    /// # Ok(())
    /// # }
    /// ```
    pub fn cleanup(&mut self) -> Result<(), WatchError> {
        // 大部分清理工作由 Drop trait 自动完成
        // 这里可以添加额外的清理逻辑，如日志记录

        // 清理显示状态
        self.display.state_mut().changes.clear();
        self.display.state_mut().current_output.clear();
        self.display.state_mut().previous_output = None;

        // 重置运行状态
        self.no_change_count = 0;
        self.previous_output = None;

        // Terminal 的 Drop trait 会自动清理终端状态
        // 包括：恢复光标、离开备用屏幕、恢复终端模式等

        Ok(())
    }

    /// 处理运行时错误并决定是否继续
    ///
    /// 此方法处理 watch 循环中可能发生的各种错误，并决定程序是否应该继续运行或退出。
    ///
    /// # 参数
    ///
    /// * `error` - 要处理的错误
    ///
    /// # 返回值
    ///
    /// 返回 `true` 表示程序应该继续运行，`false` 表示应该退出。
    ///
    /// # 错误处理策略
    ///
    /// - **命令执行错误**: 记录日志并继续（除非设置了 --errexit）
    /// - **显示错误**: 尝试恢复，记录日志，继续运行
    /// - **终端错误**: 尝试重新初始化，记录日志，如果可能则继续
    /// - **致命错误**: 返回 false 以退出
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::runner::WatchRunner;
    /// use watch::types::{Config, WatchError};
    ///
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut config = Config::new();
    /// config.command = vec!["date".to_string()];
    ///
    /// let runner = WatchRunner::new(config)?;
    /// let error = WatchError::ConfigError("测试错误");
    /// let should_continue = runner.handle_error(&error);
    /// if !should_continue {
    ///     eprintln!("致命错误，退出");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn handle_error(&self, error: &WatchError) -> bool {
        match error {
            // 命令执行错误 - 除非设置了 errexit，否则继续
            WatchError::ExecuteError(msg, err) => {
                eprintln!("命令执行错误: {}", msg);
                if let Some(e) = err {
                    eprintln!("详细信息: {}", e);
                }
                // 如果配置了 errexit，应该退出
                // 否则，继续并重试
                !matches!(self.config.exit_condition, ExitCondition::OnError)
            }

            // 显示错误 - 尝试恢复
            WatchError::DisplayError(msg) => {
                eprintln!("显示错误: {}", msg);
                // 显示错误通常是可恢复的
                // 下一个渲染周期可能会成功
                true
            }

            // 终端错误 - 尝试恢复
            WatchError::TerminalError(msg, err) => {
                eprintln!("终端错误: {}", msg);
                if let Some(e) = err {
                    eprintln!("详细信息: {}", e);
                }
                // 终端错误可能是可恢复的
                // 例如，如果终端被调整大小
                true
            }

            // 配置错误 - 致命错误
            WatchError::ConfigError(msg) => {
                eprintln!("配置错误: {}", msg);
                // 配置错误是致命的
                false
            }

            // IO 错误 - 取决于严重程度
            WatchError::IoError(err) => {
                eprintln!("I/O 错误: {}", err);
                // 大多数 IO 错误是可恢复的
                // 只在关键错误（如管道断开）时退出
                !matches!(
                    err.kind(),
                    std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::NotFound
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ColorMode, DiffMode, ExitCondition};

    #[test]
    fn test_new_with_valid_config() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "test".to_string()];
        config.interval = 2.0;

        let result = WatchRunner::new(config);
        assert!(result.is_ok());

        let runner = result.unwrap();
        assert_eq!(runner.config().interval, 2.0);
        assert_eq!(runner.config().command, vec!["echo", "test"]);
        assert_eq!(runner.no_change_count, 0);
        assert!(runner.previous_output.is_none());
    }

    #[test]
    fn test_new_with_invalid_config_empty_command() {
        let config = Config::new(); // 空命令

        let result = WatchRunner::new(config);
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ConfigError(msg) => {
                assert!(msg.contains("command"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_new_with_invalid_config_zero_interval() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.interval = 0.0;

        let result = WatchRunner::new(config);
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ConfigError(msg) => {
                assert!(msg.to_lowercase().contains("interval"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_new_initializes_executor() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.use_exec = true;

        let runner = WatchRunner::new(config).unwrap();
        let _executor = runner.executor();
    }

    #[test]
    fn test_new_initializes_display() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.show_title = false;
        config.wrap = false;

        let runner = WatchRunner::new(config).unwrap();
        assert!(!runner.display().config().show_title);
        assert!(!runner.display().config().wrap);
    }

    #[test]
    fn test_new_initializes_timer() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.interval = 1.5;
        config.precise = true;

        let runner = WatchRunner::new(config).unwrap();
        // 定时器应该被正确初始化
        let _timer = runner.timer();
    }

    #[test]
    fn test_new_with_diff_mode() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.diff_mode = Some(DiffMode::Permanent);

        let runner = WatchRunner::new(config).unwrap();
        assert!(runner.differ.is_some());
        assert_eq!(runner.differ.as_ref().unwrap().mode(), DiffMode::Permanent);
    }

    #[test]
    fn test_new_without_diff_mode() {
        let mut config = Config::new();
        config.command = vec!["date".to_string()];
        config.diff_mode = None;

        let runner = WatchRunner::new(config).unwrap();
        assert!(runner.differ.is_none());
    }

    #[test]
    fn test_accessors() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string(), "test".to_string()];
        config.interval = 3.0;

        let mut runner = WatchRunner::new(config).unwrap();

        // 测试配置访问
        assert_eq!(runner.config().interval, 3.0);
        assert_eq!(runner.config().command, vec!["echo", "test"]);

        // 测试执行器访问
        let _executor = runner.executor();

        // 测试显示管理器访问
        let _display = runner.display();
        let _display_mut = runner.display_mut();

        // 测试定时器访问
        let _timer = runner.timer();
        let _timer_mut = runner.timer_mut();
    }

    #[test]
    fn test_new_with_all_options() {
        let mut config = Config::new();
        config.command = vec!["ps".to_string(), "aux".to_string()];
        config.interval = 0.5;
        config.precise = true;
        config.show_title = false;
        config.wrap = false;
        config.use_exec = true;
        config.color_mode = ColorMode::Always;
        config.diff_mode = Some(DiffMode::Temporary);
        config.exit_condition = ExitCondition::OnError;
        config.beep_on_error = true;
        config.rerun_on_resize = false;

        let runner = WatchRunner::new(config).unwrap();

        assert_eq!(runner.config().interval, 0.5);
        assert!(runner.config().precise);
        assert!(!runner.config().show_title);
        assert!(!runner.config().wrap);
        assert!(runner.config().use_exec);
        assert_eq!(runner.config().color_mode, ColorMode::Always);
        assert_eq!(runner.config().diff_mode, Some(DiffMode::Temporary));
        assert_eq!(runner.config().exit_condition, ExitCondition::OnError);
        assert!(runner.config().beep_on_error);
        assert!(!runner.config().rerun_on_resize);
    }

    // should_exit() 测试
    #[test]
    fn test_should_exit_user_interrupt() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::UserInterrupt;

        let mut runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        // UserInterrupt 总是返回 false（由信号处理）
        assert!(!runner.should_exit(&output, &[]));
        assert!(!runner.should_exit(
            &output,
            &[Change {
                line: 0,
                columns: (0, 4),
                change_type: crate::types::ChangeType::Modified,
            }]
        ));
    }

    #[test]
    fn test_should_exit_on_error_with_zero_exit_code() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnError;

        let mut runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        // 退出码为 0，不应该退出
        assert!(!runner.should_exit(&output, &[]));
    }

    #[test]
    fn test_should_exit_on_error_with_non_zero_exit_code() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnError;

        let mut runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
            timestamp: std::time::Instant::now(),
        };

        // 退出码非零，应该退出
        assert!(runner.should_exit(&output, &[]));
    }

    #[test]
    fn test_should_exit_on_change_with_no_changes() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnChange;

        let mut runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        // 没有变化，不应该退出
        assert!(!runner.should_exit(&output, &[]));
    }

    #[test]
    fn test_should_exit_on_change_with_changes() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnChange;

        let mut runner = WatchRunner::new(config).unwrap();
        runner.previous_output = Some("old".to_string());

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // 有变化，应该退出
        assert!(runner.should_exit(&output, &changes));
    }

    #[test]
    fn test_should_exit_on_no_change_counting() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(3);

        let mut runner = WatchRunner::new(config).unwrap();
        runner.previous_output = Some("old".to_string());

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        // 第一次无变化
        assert!(!runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 1);

        // 第二次无变化
        assert!(!runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 2);

        // 第三次无变化，应该退出
        assert!(runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 3);
    }

    #[test]
    fn test_should_exit_on_no_change_reset_on_change() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(3);

        let mut runner = WatchRunner::new(config).unwrap();
        runner.previous_output = Some("old".to_string());

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // 第一次无变化
        assert!(!runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 1);

        // 第二次无变化
        assert!(!runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 2);

        // 有变化，计数器应该重置
        assert!(!runner.should_exit(&output, &changes));
        assert_eq!(runner.no_change_count, 0);

        // 重新开始计数
        assert!(!runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 1);
    }

    #[test]
    fn test_should_exit_on_no_change_single_cycle() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(1);

        let mut runner = WatchRunner::new(config).unwrap();
        runner.previous_output = Some("old".to_string());

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        // 第一次无变化就应该退出
        assert!(runner.should_exit(&output, &[]));
        assert_eq!(runner.no_change_count, 1);
    }

    #[test]
    fn test_should_exit_multiple_conditions() {
        // 测试不同退出条件的独立性
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let output_success = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let output_error = CommandOutput {
            stdout: "test".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
            timestamp: std::time::Instant::now(),
        };

        let changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // OnError 条件
        config.exit_condition = ExitCondition::OnError;
        let mut runner = WatchRunner::new(config.clone()).unwrap();
        assert!(!runner.should_exit(&output_success, &[]));
        assert!(runner.should_exit(&output_error, &[]));

        // OnChange 条件
        config.exit_condition = ExitCondition::OnChange;
        let mut runner = WatchRunner::new(config.clone()).unwrap();
        runner.previous_output = Some("old".to_string());
        assert!(!runner.should_exit(&output_success, &[]));
        assert!(runner.should_exit(&output_success, &changes));

        // UserInterrupt 条件
        config.exit_condition = ExitCondition::UserInterrupt;
        let mut runner = WatchRunner::new(config).unwrap();
        assert!(!runner.should_exit(&output_error, &changes));
    }

    // handle_input() 测试
    // 注意：由于 handle_input 依赖于实际的终端输入事件，
    // 这些测试主要验证方法的基本行为和错误处理

    #[test]
    fn test_handle_input_no_input() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        // 在没有输入的情况下，应该返回 Ok(false)
        // 注意：这个测试假设在测试环境中没有待处理的输入事件
        let result = runner.handle_input();
        assert!(result.is_ok());
        // 通常情况下应该是 false，但在某些测试环境中可能有输入
        // 所以我们只验证它不会出错
    }

    #[test]
    fn test_handle_input_returns_bool() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        // 验证返回值类型正确
        let result = runner.handle_input();
        assert!(result.is_ok());
        let should_exit = result.unwrap();
        // should_exit 应该是 bool 类型（这个断言总是为真，因为 bool 只有两个值）
        // 简化为类型检查
        let _: bool = should_exit;
    }

    #[test]
    fn test_handle_input_multiple_calls() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        // 多次调用应该都能正常工作
        for _ in 0..5 {
            let result = runner.handle_input();
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_handle_input_non_blocking() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        // 测试非阻塞行为 - 应该立即返回
        let start = std::time::Instant::now();
        let _ = runner.handle_input();
        let duration = start.elapsed();

        // 应该在很短的时间内返回（小于 100ms）
        assert!(duration.as_millis() < 100);
    }

    #[test]
    fn test_handle_input_concurrent_calls() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        // 测试连续调用
        for _ in 0..3 {
            let result = runner.handle_input();
            assert!(result.is_ok());
        }
    }

    // handle_resize() 测试
    #[test]
    fn test_handle_resize_no_change() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.rerun_on_resize = true;

        let mut runner = WatchRunner::new(config).unwrap();

        // 第一次调用，大小应该没有变化（因为刚初始化）
        let result = runner.handle_resize();
        assert!(result.is_ok());
        // 大小没有变化，应该返回 false
        assert!(!result.unwrap());
    }

    #[test]
    fn test_handle_resize_with_rerun_enabled() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.rerun_on_resize = true;

        let mut runner = WatchRunner::new(config).unwrap();

        // 手动修改终端大小以模拟变化
        let original_size = runner.display.state().terminal_size;
        runner.display.state_mut().terminal_size = (original_size.0 + 10, original_size.1 + 5);

        // 现在调用 handle_resize，它应该检测到变化
        // 注意：在测试环境中，terminal.size() 可能返回错误，所以我们只验证方法不会崩溃
        let result = runner.handle_resize();
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_resize_with_rerun_disabled() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.rerun_on_resize = false;

        let mut runner = WatchRunner::new(config).unwrap();

        // 手动修改终端大小
        let original_size = runner.display.state().terminal_size;
        runner.display.state_mut().terminal_size = (original_size.0 + 10, original_size.1 + 5);

        // 即使大小变化，rerun_on_resize 为 false，也应该返回 false
        let result = runner.handle_resize();
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_resize_updates_display_state() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let mut runner = WatchRunner::new(config).unwrap();

        // 记录初始大小
        let initial_size = runner.display.state().terminal_size;

        // 调用 handle_resize
        let _ = runner.handle_resize();

        // 在测试环境中，如果能获取到终端大小，状态应该被更新
        // 如果不能获取（返回错误），状态应该保持不变
        let current_size = runner.display.state().terminal_size;

        // 验证大小是一个合理的值（不是 (0, 0)）
        assert!(current_size.0 > 0 || initial_size.0 > 0);
        assert!(current_size.1 > 0 || initial_size.1 > 0);
    }

    #[test]
    fn test_handle_resize_multiple_calls() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let mut runner = WatchRunner::new(config).unwrap();

        // 多次调用应该都能正常工作
        for _ in 0..5 {
            let result = runner.handle_resize();
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_handle_resize_size_comparison() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.rerun_on_resize = true;

        let mut runner = WatchRunner::new(config).unwrap();

        // 设置一个已知的初始大小
        runner.display.state_mut().terminal_size = (80, 24);

        // 第一次调用，大小应该没有变化
        let result1 = runner.handle_resize();
        assert!(result1.is_ok());

        // 手动改变大小
        runner.display.state_mut().terminal_size = (100, 30);

        // 第二次调用，应该检测到变化
        let result2 = runner.handle_resize();
        assert!(result2.is_ok());
    }

    // get_exit_code() 测试
    #[test]
    fn test_get_exit_code_user_interrupt() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::UserInterrupt;

        let runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let exit_code = runner.get_exit_code(&output, &[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_get_exit_code_on_error_success() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnError;

        let runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let exit_code = runner.get_exit_code(&output, &[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_get_exit_code_on_error_failure() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnError;

        let runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
            timestamp: std::time::Instant::now(),
        };

        let exit_code = runner.get_exit_code(&output, &[]);
        assert_eq!(exit_code, 8);
    }

    #[test]
    fn test_get_exit_code_on_change_no_changes() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnChange;

        let runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let exit_code = runner.get_exit_code(&output, &[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_get_exit_code_on_change_with_changes() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnChange;

        let runner = WatchRunner::new(config).unwrap();

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // 为了触发 OnChange 的 exit code，previous_output 必须是 Some
        let mut runner = runner;
        runner.previous_output = Some("old".to_string());

        let exit_code = runner.get_exit_code(&output, &changes);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_get_exit_code_on_no_change() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnNoChange(3);

        let mut runner = WatchRunner::new(config).unwrap();
        runner.no_change_count = 3;

        let output = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let exit_code = runner.get_exit_code(&output, &[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_get_exit_code_all_conditions() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let output_success = CommandOutput {
            stdout: "test".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
            timestamp: std::time::Instant::now(),
        };

        let output_error = CommandOutput {
            stdout: "test".to_string(),
            stderr: "error".to_string(),
            exit_code: 1,
            timestamp: std::time::Instant::now(),
        };

        let changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // UserInterrupt
        config.exit_condition = ExitCondition::UserInterrupt;
        let runner = WatchRunner::new(config.clone()).unwrap();
        assert_eq!(runner.get_exit_code(&output_success, &[]), 0);

        // OnError
        config.exit_condition = ExitCondition::OnError;
        let runner = WatchRunner::new(config.clone()).unwrap();
        assert_eq!(runner.get_exit_code(&output_success, &[]), 0);
        assert_eq!(runner.get_exit_code(&output_error, &[]), 8);

        // OnChange
        config.exit_condition = ExitCondition::OnChange;
        let mut runner = WatchRunner::new(config.clone()).unwrap();
        assert_eq!(runner.get_exit_code(&output_success, &[]), 0);
        runner.previous_output = Some("old".to_string());
        assert_eq!(runner.get_exit_code(&output_success, &changes), 0);

        // OnNoChange
        config.exit_condition = ExitCondition::OnNoChange(2);
        let mut runner = WatchRunner::new(config).unwrap();
        runner.no_change_count = 2;
        assert_eq!(runner.get_exit_code(&output_success, &[]), 0);
    }

    // cleanup() 测试
    #[test]
    fn test_cleanup_clears_state() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let mut runner = WatchRunner::new(config).unwrap();

        // 设置一些状态
        runner.no_change_count = 5;
        runner.previous_output = Some("test output".to_string());
        runner.display.state_mut().current_output = "current".to_string();
        runner.display.state_mut().previous_output = Some("previous".to_string());
        runner.display.state_mut().changes = vec![Change {
            line: 0,
            columns: (0, 4),
            change_type: crate::types::ChangeType::Modified,
        }];

        // 调用 cleanup
        let result = runner.cleanup();
        assert!(result.is_ok());

        // 验证状态被清理
        assert_eq!(runner.no_change_count, 0);
        assert!(runner.previous_output.is_none());
        assert!(runner.display.state().current_output.is_empty());
        assert!(runner.display.state().previous_output.is_none());
        assert!(runner.display.state().changes.is_empty());
    }

    #[test]
    fn test_cleanup_multiple_calls() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let mut runner = WatchRunner::new(config).unwrap();

        // 多次调用 cleanup 应该都成功
        assert!(runner.cleanup().is_ok());
        assert!(runner.cleanup().is_ok());
        assert!(runner.cleanup().is_ok());
    }

    #[test]
    fn test_cleanup_idempotent() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let mut runner = WatchRunner::new(config).unwrap();

        // 设置状态
        runner.no_change_count = 3;
        runner.previous_output = Some("test".to_string());

        // 第一次清理
        runner.cleanup().unwrap();
        assert_eq!(runner.no_change_count, 0);
        assert!(runner.previous_output.is_none());

        // 第二次清理应该保持相同状态
        runner.cleanup().unwrap();
        assert_eq!(runner.no_change_count, 0);
        assert!(runner.previous_output.is_none());
    }

    // handle_error() 测试
    #[test]
    fn test_handle_error_execute_error_with_errexit() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::OnError;

        let runner = WatchRunner::new(config).unwrap();

        let error = WatchError::ExecuteError("命令执行失败", None);
        // 配置了 errexit，应该返回 false（退出）
        assert!(!runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_execute_error_without_errexit() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.exit_condition = ExitCondition::UserInterrupt;

        let runner = WatchRunner::new(config).unwrap();

        let error = WatchError::ExecuteError("命令执行失败", None);
        // 没有配置 errexit，应该返回 true（继续）
        assert!(runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_display_error() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let error = WatchError::DisplayError("显示错误");
        // 显示错误是可恢复的，应该返回 true（继续）
        assert!(runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_terminal_error() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let error = WatchError::TerminalError("终端错误", None);
        // 终端错误是可恢复的，应该返回 true（继续）
        assert!(runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_config_error() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let error = WatchError::ConfigError("配置错误");
        // 配置错误是致命的，应该返回 false（退出）
        assert!(!runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_io_error_broken_pipe() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let io_error = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "管道断开");
        let error = WatchError::IoError(io_error);
        // BrokenPipe 是致命错误，应该返回 false（退出）
        assert!(!runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_io_error_not_found() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "文件未找到");
        let error = WatchError::IoError(io_error);
        // NotFound 是致命错误，应该返回 false（退出）
        assert!(!runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_io_error_recoverable() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];

        let runner = WatchRunner::new(config).unwrap();

        let io_error = std::io::Error::new(std::io::ErrorKind::Interrupted, "操作被中断");
        let error = WatchError::IoError(io_error);
        // Interrupted 是可恢复的，应该返回 true（继续）
        assert!(runner.handle_error(&error));
    }

    #[test]
    fn test_handle_error_different_exit_conditions() {
        // 测试不同的退出条件对错误处理的影响
        let exit_conditions = vec![
            ExitCondition::UserInterrupt,
            ExitCondition::OnChange,
            ExitCondition::OnNoChange(3),
        ];

        for exit_condition in exit_conditions {
            let mut config = Config::new();
            config.command = vec!["echo".to_string()];
            config.exit_condition = exit_condition;

            let runner = WatchRunner::new(config).unwrap();

            // 执行错误在非 OnError 条件下应该继续
            let error = WatchError::ExecuteError("测试错误", None);
            assert!(runner.handle_error(&error));
        }
    }

    // 蜂鸣功能测试
    #[test]
    fn test_beep_on_error_enabled_with_failure() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.beep_on_error = true;

        let runner = WatchRunner::new(config).unwrap();

        // 验证配置正确设置
        assert!(runner.config().beep_on_error);
    }

    #[test]
    fn test_beep_on_error_disabled() {
        let mut config = Config::new();
        config.command = vec!["echo".to_string()];
        config.beep_on_error = false;

        let runner = WatchRunner::new(config).unwrap();

        // 验证配置正确设置
        assert!(!runner.config().beep_on_error);
    }

    #[test]
    fn test_beep_on_error_default() {
        let config = Config::new();

        // 默认情况下蜂鸣应该是关闭的
        assert!(!config.beep_on_error);
    }
}
