//! 定时器和信号处理
//!
//! 本模块提供定时器功能和 Ctrl+C 信号处理。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// 定时器
///
/// 提供按指定间隔执行任务的功能，支持 Ctrl+C 信号处理。
///
/// # 示例
///
/// ```no_run
/// use tload::timer::Timer;
///
/// let timer = Timer::new(5);
///
/// while timer.is_running() {
///     // 执行任务
///     println!("执行任务");
///     
///     // 等待下一次执行
///     timer.sleep();
/// }
/// ```
pub struct Timer {
    /// 时间间隔
    interval: Duration,

    /// 运行状态
    running: Arc<AtomicBool>,
}

impl Timer {
    /// 创建新的定时器
    ///
    /// 自动设置 Ctrl+C 信号处理器，当用户按下 Ctrl+C 时停止定时器。
    ///
    /// # 参数
    ///
    /// - `interval_secs`: 时间间隔（秒）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::timer::Timer;
    ///
    /// let timer = Timer::new(5);
    /// ```
    pub fn new(interval_secs: u64) -> Self {
        let running = Arc::new(AtomicBool::new(true));

        // 设置 Ctrl+C 信号处理器
        let r = running.clone();
        let _ = ctrlc::set_handler(move || {
            r.store(false, Ordering::SeqCst);
        });

        Timer {
            interval: Duration::from_secs(interval_secs),
            running,
        }
    }

    /// 检查定时器是否正在运行
    ///
    /// # 返回值
    ///
    /// - `true`: 定时器正在运行
    /// - `false`: 定时器已停止（用户按下了 Ctrl+C）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::timer::Timer;
    ///
    /// let timer = Timer::new(5);
    ///
    /// while timer.is_running() {
    ///     // 执行任务
    /// }
    /// ```
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// 休眠指定的时间间隔
    ///
    /// 阻塞当前线程，等待指定的时间间隔。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::timer::Timer;
    ///
    /// let timer = Timer::new(5);
    /// timer.sleep();
    /// ```
    pub fn sleep(&self) {
        std::thread::sleep(self.interval);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer_new() {
        let timer = Timer::new(5);
        assert!(timer.is_running());
    }

    #[test]
    fn test_timer_is_running() {
        let timer = Timer::new(1);
        assert!(timer.is_running());
    }

    #[test]
    fn test_timer_sleep() {
        let timer = Timer::new(1);
        let start = std::time::Instant::now();
        timer.sleep();
        let elapsed = start.elapsed();

        // 应该等待了大约 1 秒
        assert!(elapsed >= Duration::from_millis(900));
        assert!(elapsed <= Duration::from_millis(1100));
    }
}
