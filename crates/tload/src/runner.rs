//! 主运行器
//!
//! 本模块负责协调所有组件，实现主运行循环。

use crate::collector::LoadCollector;
use crate::config::Config;
use crate::renderer::{GraphRenderer, RenderConfig};
use crate::terminal::Terminal;
use crate::timer::Timer;
use crate::types::LoadData;
use thiserror::Error;

/// 运行器错误
#[derive(Debug, Error)]
pub enum RunnerError {
    /// 终端初始化失败
    #[error("终端初始化失败: {0}")]
    TerminalInit(String),

    /// 获取终端尺寸失败
    #[error("获取终端尺寸失败: {0}")]
    TerminalSize(String),

    /// 终端操作失败
    #[error("终端操作失败: {0}")]
    TerminalOp(String),

    /// 数据采集失败
    #[error("数据采集失败: {0}")]
    Collect(String),
}

/// 主运行器
///
/// 协调所有组件，实现 tload 的主要功能。
///
/// # 示例
///
/// ```no_run
/// use tload::runner::Runner;
/// use tload::config::Config;
///
/// let config = Config {
///     delay: 5,
///     scale: 1,
///     tty_path: None,
/// };
/// let mut runner = Runner::new(config).unwrap();
///
/// if let Err(e) = runner.run() {
///     eprintln!("错误: {}", e);
/// }
/// ```
pub struct Runner {
    config: Config,
    collector: LoadCollector,
    terminal: Terminal,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// 根据配置初始化终端和数据采集器。
    ///
    /// # 参数
    ///
    /// - `config`: 运行配置
    ///
    /// # 返回值
    ///
    /// - `Ok(Runner)`: 成功创建运行器
    /// - `Err(RunnerError)`: 创建失败
    ///
    /// # 错误
    ///
    /// 当终端初始化失败时返回 `TerminalInit` 错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::Runner;
    /// use tload::config::Config;
    ///
    /// let config = Config {
    ///     delay: 5,
    ///     scale: 1,
    ///     tty_path: None,
    /// };
    /// let runner = Runner::new(config).unwrap();
    /// ```
    pub fn new(config: Config) -> Result<Self, RunnerError> {
        let terminal = if let Some(ref tty) = config.tty_path {
            Terminal::with_tty(tty).map_err(|e| RunnerError::TerminalInit(e.to_string()))?
        } else {
            Terminal::new().map_err(|e| RunnerError::TerminalInit(e.to_string()))?
        };

        Ok(Runner {
            config,
            collector: LoadCollector::new(),
            terminal,
        })
    }

    /// 运行主循环
    ///
    /// 执行以下操作：
    /// 1. 采集负载数据
    /// 2. 更新渲染器
    /// 3. 渲染图形
    /// 4. 显示到终端
    /// 5. 等待下一次更新
    ///
    /// 循环持续运行直到用户按下 Ctrl+C。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 正常退出
    /// - `Err(RunnerError)`: 运行出错
    ///
    /// # 错误
    ///
    /// 可能返回以下错误：
    /// - `TerminalSize`: 无法获取终端尺寸
    /// - `TerminalOp`: 终端操作失败
    /// - `Collect`: 数据采集失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::Runner;
    /// use tload::config::Config;
    ///
    /// let config = Config {
    ///     delay: 5,
    ///     scale: 1,
    ///     tty_path: None,
    /// };
    /// let mut runner = Runner::new(config).unwrap();
    ///
    /// if let Err(e) = runner.run() {
    ///     eprintln!("错误: {}", e);
    /// }
    /// ```
    pub fn run(&mut self) -> Result<(), RunnerError> {
        // 获取终端尺寸
        let terminal_size = self
            .terminal
            .size()
            .map_err(|e| RunnerError::TerminalSize(e.to_string()))?;

        // 转换为 u16 类型
        let terminal_size_u16 = (terminal_size.0 as u16, terminal_size.1 as u16);

        // 初始化组件
        let render_config = RenderConfig::new(Some(self.config.scale as f64));
        let mut renderer = GraphRenderer::new(render_config, terminal_size_u16);
        let timer = Timer::new(self.config.delay);

        // 隐藏光标
        self.terminal
            .hide_cursor()
            .map_err(|e| RunnerError::TerminalOp(e.to_string()))?;

        // 主循环
        while timer.is_running() {
            // 采集负载数据
            let load = self
                .collector
                .collect()
                .map_err(|e| RunnerError::Collect(e.to_string()))?;

            // 创建 LoadData 并更新渲染器
            let load_data = LoadData::new(load, 0.0, 0.0);
            renderer.update(load_data);

            // 渲染图形
            let output = renderer.render();

            // 清屏并显示
            self.terminal
                .clear()
                .map_err(|e| RunnerError::TerminalOp(e.to_string()))?;

            self.terminal
                .write(&output)
                .map_err(|e| RunnerError::TerminalOp(e.to_string()))?;

            // 等待下一次更新
            timer.sleep();
        }

        // 显示光标
        self.terminal
            .show_cursor()
            .map_err(|e| RunnerError::TerminalOp(e.to_string()))?;

        Ok(())
    }
}
