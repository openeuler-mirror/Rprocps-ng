//! 主运行器
//!
//! 本模块负责协调所有组件，实现主运行循环。
//! 主要功能：
//! - 初始化所有组件
//! - 运行主循环（收集、渲染、显示）
//! - 处理信号和退出
//! - 清理资源

use crate::collector::LoadCollector;
use crate::config::Config;
use crate::renderer::{GraphRenderer, RenderConfig};
use crate::terminal::Terminal;
use crate::timer::IntervalTimer;
use crate::types::{LoadData, TloadError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 主运行器
///
/// 协调所有组件，实现 tload 的主要功能。
///
/// # 示例
///
/// ```no_run
/// use tload::runner::TloadRunner;
/// use tload::config::Config;
///
/// #[tokio::main]
/// async fn main() {
///     let config = Config {
///         delay: 5,
///         scale: 1,
///         tty_path: None,
///     };
///     let mut runner = TloadRunner::new(config).unwrap();
///     
///     if let Err(e) = runner.run().await {
///         eprintln!("Error: {}", e);
///     }
/// }
/// ```
pub struct TloadRunner {
    /// 配置
    config: Config,

    /// 负载收集器
    collector: LoadCollector,

    /// 图形渲染器
    renderer: GraphRenderer,

    /// 终端控制器
    terminal: Terminal,

    /// 间隔定时器
    timer: IntervalTimer,

    /// 退出标志
    should_exit: Arc<AtomicBool>,
}

impl TloadRunner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// - `config`: 配置
    ///
    /// # 返回值
    ///
    /// - `Ok(TloadRunner)`: 成功创建运行器
    /// - `Err(TloadError)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::TloadRunner;
    /// use tload::config::Config;
    ///
    /// let config = Config {
    ///     delay: 5,
    ///     scale: 1,
    ///     tty_path: None,
    /// };
    /// let runner = TloadRunner::new(config).unwrap();
    /// ```
    pub fn new(config: Config) -> Result<Self, TloadError> {
        // 创建负载收集器
        let collector = LoadCollector;

        // 创建终端控制器
        let terminal = Terminal::new(
            config
                .tty_path
                .clone()
                .map(|p| p.to_string_lossy().to_string()),
        )?;
        let terminal_size = terminal.size();

        // 创建渲染配置
        let render_config = RenderConfig::new(Some(config.scale as f64));

        // 创建图形渲染器
        let renderer = GraphRenderer::new(render_config, terminal_size);

        // 创建间隔定时器
        let timer = IntervalTimer::new(config.delay as f64);

        // 创建退出标志
        let should_exit = Arc::new(AtomicBool::new(false));

        Ok(Self {
            config,
            collector,
            renderer,
            terminal,
            timer,
            should_exit,
        })
    }

    /// 初始化运行器
    ///
    /// 执行以下操作：
    /// - 初始化终端
    /// - 设置信号处理器
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功初始化
    /// - `Err(TloadError)`: 初始化失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::TloadRunner;
    /// use tload::config::Config;
    ///
    /// # #[tokio::main]
    /// # async fn main() {
    /// let config = Config {
    ///     delay: 5,
    ///     scale: 1,
    ///     tty_path: None,
    /// };
    /// let mut runner = TloadRunner::new(config).unwrap();
    /// runner.init().unwrap();
    /// # }
    /// ```
    pub fn init(&mut self) -> Result<(), TloadError> {
        // 初始化终端
        self.terminal.init()?;

        // 设置信号处理器（Ctrl+C）
        self.setup_signal_handler()?;

        Ok(())
    }

    /// 设置信号处理器
    ///
    /// 处理 Ctrl+C 信号，优雅退出。
    fn setup_signal_handler(&self) -> Result<(), TloadError> {
        let should_exit = Arc::clone(&self.should_exit);

        tokio::spawn(async move {
            if let Err(e) = tokio::signal::ctrl_c().await {
                eprintln!("Failed to listen for Ctrl+C: {}", e);
            } else {
                should_exit.store(true, Ordering::SeqCst);
            }
        });

        Ok(())
    }

    /// 运行主循环
    ///
    /// 执行以下操作：
    /// 1. 收集负载数据
    /// 2. 更新渲染器
    /// 3. 渲染图形
    /// 4. 显示到终端
    /// 5. 检查退出条件
    /// 6. 等待下一次更新
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 正常退出
    /// - `Err(TloadError)`: 运行出错
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::TloadRunner;
    /// use tload::config::Config;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = Config {
    ///         delay: 5,
    ///         scale: 1,
    ///         tty_path: None,
    ///     };
    ///     let mut runner = TloadRunner::new(config).unwrap();
    ///     
    ///     if let Err(e) = runner.run().await {
    ///         eprintln!("Error: {}", e);
    ///     }
    /// }
    /// ```
    pub async fn run(&mut self) -> Result<(), TloadError> {
        // 初始化
        self.init()?;

        // 主循环
        loop {
            // 1. 收集负载数据
            let load1 = self.collector.collect()?;
            let load_data = LoadData::new(load1, 0.0, 0.0);

            // 2. 更新渲染器
            self.renderer.update(load_data);

            // 3. 渲染图形
            let graph = self.renderer.render();

            // 4. 显示到终端
            self.terminal.clear()?;
            self.terminal.move_cursor(0, 0)?;
            self.terminal.write(&graph)?;
            self.terminal.flush()?;

            // 5. 检查退出条件
            if self.should_exit() {
                break;
            }

            // 6. 等待下一次更新
            self.timer.wait_next().await;

            // 更新终端大小（如果改变）
            self.terminal.update_size()?;
            let new_size = self.terminal.size();
            self.renderer.update_terminal_size(new_size);
        }

        // 清理
        self.cleanup()?;

        Ok(())
    }

    /// 检查是否应该退出
    ///
    /// # 返回值
    ///
    /// - `true`: 应该退出
    /// - `false`: 继续运行
    pub fn should_exit(&self) -> bool {
        self.should_exit.load(Ordering::SeqCst)
    }

    /// 清理资源
    ///
    /// 执行以下操作：
    /// - 恢复终端状态
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功清理
    /// - `Err(TloadError)`: 清理失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::runner::TloadRunner;
    /// use tload::config::Config;
    ///
    /// let config = Config {
    ///     delay: 5,
    ///     scale: 1,
    ///     tty_path: None,
    /// };
    /// let mut runner = TloadRunner::new(config).unwrap();
    /// runner.cleanup().unwrap();
    /// ```
    pub fn cleanup(&mut self) -> Result<(), TloadError> {
        // 恢复终端状态
        self.terminal.restore()?;

        Ok(())
    }

    /// 获取配置的引用
    ///
    /// # 返回值
    ///
    /// 返回配置的不可变引用
    pub fn config(&self) -> &Config {
        &self.config
    }
}

impl Drop for TloadRunner {
    /// 清理运行器
    ///
    /// 确保在运行器被销毁时清理资源。
    fn drop(&mut self) {
        // 尽力清理，忽略错误
        let _ = self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runner_new() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let result = TloadRunner::new(config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_config_access() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let runner = TloadRunner::new(config.clone()).unwrap();

        assert_eq!(runner.config().delay, 5);
        assert_eq!(runner.config().scale, 1);
    }

    #[test]
    fn test_runner_should_exit_initial() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let runner = TloadRunner::new(config).unwrap();

        // 初始状态应该是 false
        assert!(!runner.should_exit());
    }

    #[test]
    fn test_runner_should_exit_set() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let runner = TloadRunner::new(config).unwrap();

        // 设置退出标志
        runner.should_exit.store(true, Ordering::SeqCst);

        assert!(runner.should_exit());
    }

    #[test]
    fn test_runner_cleanup() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let mut runner = TloadRunner::new(config).unwrap();

        let result = runner.cleanup();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_cleanup_multiple() {
        let config = Config {
            delay: 5,
            scale: 1,
            tty_path: None,
        };
        let mut runner = TloadRunner::new(config).unwrap();

        // 多次清理应该都能成功
        assert!(runner.cleanup().is_ok());
        assert!(runner.cleanup().is_ok());
    }

    #[test]
    fn test_runner_with_custom_config() {
        let config = Config {
            delay: 2,
            scale: 2,
            tty_path: None,
        };

        let runner = TloadRunner::new(config).unwrap();

        assert_eq!(runner.config().delay, 2);
        assert_eq!(runner.config().scale, 2);
    }

    #[test]
    fn test_runner_drop() {
        // 测试 Drop trait
        {
            let config = Config {
                delay: 5,
                scale: 1,
                tty_path: None,
            };
            let _runner = TloadRunner::new(config).unwrap();
            // runner 在这里被 drop，应该自动清理
        }
        // 如果清理正确，不应该 panic
    }
}
