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

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration};

    #[test]
    fn test_timer_new() {
        let timer = IntervalTimer::new(2.0);
        assert_eq!(timer.interval(), Duration::from_secs_f64(2.0));
        assert!(timer.last_run().is_none());
    }

    #[test]
    fn test_timer_new_small_interval() {
        let timer = IntervalTimer::new(0.1);
        assert_eq!(timer.interval(), Duration::from_secs_f64(0.1));
    }

    #[test]
    fn test_timer_new_large_interval() {
        let timer = IntervalTimer::new(3600.0);
        assert_eq!(timer.interval(), Duration::from_secs_f64(3600.0));
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_new_zero() {
        IntervalTimer::new(0.0);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_new_negative() {
        IntervalTimer::new(-1.0);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_new_nan() {
        IntervalTimer::new(f64::NAN);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_new_infinity() {
        IntervalTimer::new(f64::INFINITY);
    }

    #[test]
    fn test_timer_reset() {
        let mut timer = IntervalTimer::new(1.0);
        timer.last_run = Some(Instant::now());
        assert!(timer.last_run().is_some());
        
        timer.reset();
        assert!(timer.last_run().is_none());
    }

    #[test]
    fn test_timer_interval_getter() {
        let timer = IntervalTimer::new(2.5);
        assert_eq!(timer.interval(), Duration::from_secs_f64(2.5));
    }

    #[test]
    fn test_timer_last_run_getter() {
        let timer = IntervalTimer::new(1.0);
        assert!(timer.last_run().is_none());
    }

    #[test]
    fn test_timer_set_interval() {
        let mut timer = IntervalTimer::new(2.0);
        assert_eq!(timer.interval(), Duration::from_secs_f64(2.0));
        
        timer.set_interval(3.0);
        assert_eq!(timer.interval(), Duration::from_secs_f64(3.0));
    }

    #[test]
    fn test_timer_set_interval_small() {
        let mut timer = IntervalTimer::new(2.0);
        timer.set_interval(0.01);
        assert_eq!(timer.interval(), Duration::from_secs_f64(0.01));
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_set_interval_zero() {
        let mut timer = IntervalTimer::new(2.0);
        timer.set_interval(0.0);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_set_interval_negative() {
        let mut timer = IntervalTimer::new(2.0);
        timer.set_interval(-1.0);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_set_interval_nan() {
        let mut timer = IntervalTimer::new(2.0);
        timer.set_interval(f64::NAN);
    }

    #[test]
    #[should_panic(expected = "Interval must be positive and finite")]
    fn test_timer_set_interval_infinity() {
        let mut timer = IntervalTimer::new(2.0);
        timer.set_interval(f64::INFINITY);
    }

    #[tokio::test]
    async fn test_timer_wait_next_first_time() {
        let mut timer = IntervalTimer::new(0.1);
        assert!(timer.last_run().is_none());
        
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 应该等待了大约 0.1 秒
        assert!(elapsed >= Duration::from_millis(90));
        assert!(elapsed <= Duration::from_millis(150));
        assert!(timer.last_run().is_some());
    }

    #[tokio::test]
    async fn test_timer_wait_next_subsequent() {
        let mut timer = IntervalTimer::new(0.1);
        
        // 第一次等待
        timer.wait_next().await;
        
        // 第二次等待
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 应该等待了大约 0.1 秒
        assert!(elapsed >= Duration::from_millis(90));
        assert!(elapsed <= Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_timer_wait_next_with_work() {
        let mut timer = IntervalTimer::new(0.2);
        
        // 第一次等待
        timer.wait_next().await;
        
        // 模拟一些工作（50ms）
        sleep(Duration::from_millis(50)).await;
        
        // 第二次等待应该只等待剩余时间（约 150ms）
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 应该等待了大约 150ms（200ms - 50ms）
        assert!(elapsed >= Duration::from_millis(140));
        assert!(elapsed <= Duration::from_millis(200));
    }

    #[tokio::test]
    async fn test_timer_wait_next_overtime() {
        let mut timer = IntervalTimer::new(0.1);
        
        // 第一次等待
        timer.wait_next().await;
        
        // 模拟工作时间超过间隔（150ms > 100ms）
        sleep(Duration::from_millis(150)).await;
        
        // 第二次等待应该立即返回
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 应该几乎立即返回（小于 10ms）
        assert!(elapsed <= Duration::from_millis(10));
    }

    #[tokio::test]
    async fn test_timer_multiple_iterations() {
        let mut timer = IntervalTimer::new(0.05);
        let start = Instant::now();
        
        // 执行 5 次
        for _ in 0..5 {
            timer.wait_next().await;
        }
        
        let total_elapsed = start.elapsed();
        
        // 总时间应该约为 5 * 0.05 = 0.25 秒
        assert!(total_elapsed >= Duration::from_millis(240));
        assert!(total_elapsed <= Duration::from_millis(300));
    }

    #[tokio::test]
    async fn test_timer_reset_behavior() {
        let mut timer = IntervalTimer::new(0.1);
        
        // 第一次等待
        timer.wait_next().await;
        assert!(timer.last_run().is_some());
        
        // 重置定时器
        timer.reset();
        assert!(timer.last_run().is_none());
        
        // 重置后应该等待完整的间隔
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        assert!(elapsed >= Duration::from_millis(90));
        assert!(elapsed <= Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_timer_change_interval_during_run() {
        let mut timer = IntervalTimer::new(0.1);
        
        // 第一次等待
        timer.wait_next().await;
        
        // 改变间隔
        timer.set_interval(0.2);
        
        // 第二次等待应该使用新的间隔
        let start = Instant::now();
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 应该等待了大约 0.2 秒
        assert!(elapsed >= Duration::from_millis(190));
        assert!(elapsed <= Duration::from_millis(250));
    }

    #[test]
    fn test_timer_debug_format() {
        let timer = IntervalTimer::new(2.0);
        let debug_str = format!("{:?}", timer);
        assert!(debug_str.contains("IntervalTimer"));
    }

    #[tokio::test]
    async fn test_timer_precision() {
        let mut timer = IntervalTimer::new(0.1);
        let mut timings = Vec::new();
        
        let start = Instant::now();
        for _ in 0..10 {
            timer.wait_next().await;
            timings.push(start.elapsed());
        }
        
        // 检查每次间隔的精度
        for i in 1..timings.len() {
            let interval = timings[i] - timings[i - 1];
            // 每次间隔应该接近 100ms
            assert!(interval >= Duration::from_millis(90));
            assert!(interval <= Duration::from_millis(150));
        }
    }

    #[tokio::test]
    async fn test_timer_very_short_interval() {
        let mut timer = IntervalTimer::new(0.01); // 10ms
        let start = Instant::now();
        
        timer.wait_next().await;
        let elapsed = start.elapsed();
        
        // 即使是很短的间隔也应该能正常工作
        assert!(elapsed >= Duration::from_millis(5));
        assert!(elapsed <= Duration::from_millis(30));
    }

    #[test]
    fn test_timer_interval_conversion() {
        let timer = IntervalTimer::new(1.5);
        let interval = timer.interval();
        
        // 验证转换精度
        assert_eq!(interval.as_secs_f64(), 1.5);
    }

    #[tokio::test]
    async fn test_timer_concurrent_safety() {
        let mut timer = IntervalTimer::new(0.05);
        
        // 连续快速调用
        for _ in 0..3 {
            timer.wait_next().await;
        }
        
        // 应该能正常完成
        assert!(timer.last_run().is_some());
    }
}