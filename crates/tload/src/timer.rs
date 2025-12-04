//! 时间间隔控制
//!
//! 本模块负责实现精确的时间间隔控制。
//! 主要功能：
//! - 异步等待指定时间间隔
//! - 时间补偿（考虑执行时间）
//! - 精确的间隔控制

use tokio::time::{sleep, Duration, Instant};

/// 间隔定时器
///
/// 提供精确的时间间隔控制，支持时间补偿。
///
/// # 示例
///
/// ```no_run
/// use tload::timer::IntervalTimer;
///
/// #[tokio::main]
/// async fn main() {
///     let mut timer = IntervalTimer::new(2.0);
///     
///     loop {
///         // 执行任务
///         println!("执行任务");
///         
///         // 等待下一次执行
///         timer.wait_next().await;
///     }
/// }
/// ```
#[derive(Debug)]
pub struct IntervalTimer {
    /// 时间间隔
    interval: Duration,
    
    /// 上次运行时间
    last_run: Option<Instant>,
}

impl IntervalTimer {
    /// 创建新的间隔定时器
    ///
    /// # 参数
    ///
    /// - `interval_secs`: 时间间隔（秒）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::timer::IntervalTimer;
    ///
    /// let timer = IntervalTimer::new(2.0);
    /// ```
    ///
    /// # Panics
    ///
    /// 如果 interval_secs 为负数、零、NaN 或无限大，将会 panic。
    pub fn new(interval_secs: f64) -> Self {
        assert!(
            interval_secs > 0.0 && interval_secs.is_finite(),
            "Interval must be positive and finite, got {}",
            interval_secs
        );
        
        // 将秒数转换为 Duration
        let interval = Duration::from_secs_f64(interval_secs);
        
        Self {
            interval,
            last_run: None,
        }
    }

    /// 等待到下一次执行时间
    ///
    /// 此方法会计算距离下次执行还需要等待的时间，并异步等待。
    /// 如果执行时间超过了间隔时间，则立即返回。
    ///
    /// # 时间补偿
    ///
    /// 定时器会记录上次运行的时间，并在下次等待时补偿执行时间。
    /// 这样可以保证长期运行时的时间精度。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::timer::IntervalTimer;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let mut timer = IntervalTimer::new(1.0);
    ///     
    ///     for i in 0..5 {
    ///         println!("第 {} 次执行", i + 1);
    ///         timer.wait_next().await;
    ///     }
    /// }
    /// ```
    pub async fn wait_next(&mut self) {
        if let Some(last) = self.last_run {
            // 计算已经过去的时间
            let elapsed = last.elapsed();
            
            // 如果还没到下次执行时间，等待剩余时间
            if elapsed < self.interval {
                let remaining = self.interval - elapsed;
                sleep(remaining).await;
            }
            // 如果已经超过间隔时间，立即返回（不等待）
        } else {
            // 第一次运行，等待完整的间隔时间
            sleep(self.interval).await;
        }
        
        // 更新上次运行时间
        self.last_run = Some(Instant::now());
    }

    /// 重置定时器
    ///
    /// 清除上次运行时间，下次调用 `wait_next()` 时将等待完整的间隔时间。
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::timer::IntervalTimer;
    ///
    /// let mut timer = IntervalTimer::new(2.0);
    /// timer.reset();
    /// ```
    pub fn reset(&mut self) {
        self.last_run = None;
    }

    /// 获取时间间隔
    ///
    /// # 返回值
    ///
    /// 返回时间间隔（Duration）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::timer::IntervalTimer;
    ///
    /// let timer = IntervalTimer::new(2.0);
    /// let interval = timer.interval();
    /// ```
    pub fn interval(&self) -> Duration {
        self.interval
    }

    /// 获取上次运行时间
    ///
    /// # 返回值
    ///
    /// - `Some(Instant)`: 上次运行的时间
    /// - `None`: 还未运行过
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::timer::IntervalTimer;
    ///
    /// let timer = IntervalTimer::new(2.0);
    /// assert!(timer.last_run().is_none());
    /// ```
    pub fn last_run(&self) -> Option<Instant> {
        self.last_run
    }

    /// 设置新的时间间隔
    ///
    /// # 参数
    ///
    /// - `interval_secs`: 新的时间间隔（秒）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::timer::IntervalTimer;
    ///
    /// let mut timer = IntervalTimer::new(2.0);
    /// timer.set_interval(1.0);
    /// ```
    ///
    /// # Panics
    ///
    /// 如果 interval_secs 为负数、零、NaN 或无限大，将会 panic。
    pub fn set_interval(&mut self, interval_secs: f64) {
        assert!(
            interval_secs > 0.0 && interval_secs.is_finite(),
            "Interval must be positive and finite, got {}",
            interval_secs
        );
        
        self.interval = Duration::from_secs_f64(interval_secs);
    }
}