//! 时间间隔控制
//!
//! 本模块负责控制命令执行的时间间隔，包括：
//! - 简单间隔模式
//! - 精确间隔模式（补偿执行时间）
//! - 异步等待

use std::time::{Duration, Instant};

/// 时间间隔控制器
///
/// 负责控制命令执行的时间间隔，支持简单模式和精确模式。
///
/// # 字段
///
/// - `interval`: 执行间隔（Duration）
/// - `precise`: 是否使用精确模式
/// - `last_run`: 上次执行的时间戳（仅在精确模式下使用）
///
/// # 示例
///
/// ```rust
/// use watch::timer::IntervalTimer;
///
/// // 创建 2 秒间隔的计时器
/// let timer = IntervalTimer::new(2.0, false);
/// ```
#[derive(Debug)]
pub struct IntervalTimer {
    /// 执行间隔
    interval: Duration,
    /// 是否使用精确模式（补偿执行时间）
    precise: bool,
    /// 上次执行的时间戳（仅在精确模式下使用）
    last_run: Option<Instant>,
}

impl IntervalTimer {
    /// 创建新的时间间隔控制器
    ///
    /// # 参数
    ///
    /// - `interval`: 执行间隔（秒），必须大于 0
    /// - `precise`: 是否使用精确模式
    ///   - `false`: 简单模式，每次执行后等待固定时间
    ///   - `true`: 精确模式，补偿命令执行时间
    ///
    /// # Panics
    ///
    /// 如果 `interval` 小于等于 0，会 panic
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// // 简单模式
    /// let timer = IntervalTimer::new(2.0, false);
    ///
    /// // 精确模式
    /// let timer_precise = IntervalTimer::new(1.0, true);
    /// ```
    pub fn new(interval: f64, precise: bool) -> Self {
        assert!(interval > 0.0, "Interval must be greater than 0");

        Self {
            interval: Duration::from_secs_f64(interval),
            precise,
            last_run: None,
        }
    }

    /// 设置执行间隔
    ///
    /// # 参数
    ///
    /// - `interval`: 新的执行间隔（秒），必须大于 0
    ///
    /// # Panics
    ///
    /// 如果 `interval` 小于等于 0，会 panic
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// let mut timer = IntervalTimer::new(2.0, false);
    /// timer.set_interval(1.0);
    /// ```
    pub fn set_interval(&mut self, interval: f64) {
        assert!(interval > 0.0, "Interval must be greater than 0");
        self.interval = Duration::from_secs_f64(interval);
    }

    /// 设置精确模式
    ///
    /// # 参数
    ///
    /// - `precise`: 是否使用精确模式
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// let mut timer = IntervalTimer::new(2.0, false);
    /// timer.set_precise(true);
    /// ```
    pub fn set_precise(&mut self, precise: bool) {
        self.precise = precise;
    }

    /// 简单等待模式
    ///
    /// 等待固定的间隔时间，不考虑命令执行时间。
    ///
    /// # 实现
    ///
    /// 使用 `tokio::time::sleep` 等待 `interval` 时间，然后更新 `last_run`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// # async fn example() {
    /// let mut timer = IntervalTimer::new(2.0, false);
    ///
    /// // 等待 2 秒
    /// timer.wait_simple().await;
    /// # }
    /// ```
    pub async fn wait_simple(&mut self) {
        tokio::time::sleep(self.interval).await;
        self.last_run = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_simple_mode() {
        let timer = IntervalTimer::new(2.0, false);
        assert_eq!(timer.interval, Duration::from_secs(2));
        assert!(!timer.precise);
        assert!(timer.last_run.is_none());
    }

    #[test]
    fn test_new_precise_mode() {
        let timer = IntervalTimer::new(1.5, true);
        assert_eq!(timer.interval, Duration::from_secs_f64(1.5));
        assert!(timer.precise);
        assert!(timer.last_run.is_none());
    }

    #[test]
    #[should_panic(expected = "Interval must be greater than 0")]
    fn test_new_zero_interval() {
        IntervalTimer::new(0.0, false);
    }

    #[test]
    #[should_panic(expected = "Interval must be greater than 0")]
    fn test_new_negative_interval() {
        IntervalTimer::new(-1.0, false);
    }

    #[test]
    fn test_set_interval() {
        let mut timer = IntervalTimer::new(2.0, false);
        assert_eq!(timer.interval, Duration::from_secs(2));

        timer.set_interval(3.5);
        assert_eq!(timer.interval, Duration::from_secs_f64(3.5));
    }

    #[test]
    #[should_panic(expected = "Interval must be greater than 0")]
    fn test_set_interval_zero() {
        let mut timer = IntervalTimer::new(2.0, false);
        timer.set_interval(0.0);
    }

    #[test]
    #[should_panic(expected = "Interval must be greater than 0")]
    fn test_set_interval_negative() {
        let mut timer = IntervalTimer::new(2.0, false);
        timer.set_interval(-1.0);
    }

    #[test]
    fn test_set_precise() {
        let mut timer = IntervalTimer::new(2.0, false);
        assert!(!timer.precise);

        timer.set_precise(true);
        assert!(timer.precise);

        timer.set_precise(false);
        assert!(!timer.precise);
    }

    // Task 6.2 测试
    #[tokio::test]
    async fn test_wait_simple() {
        let mut timer = IntervalTimer::new(0.1, false);
        let start = Instant::now();

        timer.wait_simple().await;

        let elapsed = start.elapsed();
        // 应该等待至少 0.1 秒
        assert!(elapsed >= Duration::from_millis(100));
        // 但不应该超过太多（允许 50ms 误差）
        assert!(elapsed < Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_wait_simple_updates_last_run() {
        let mut timer = IntervalTimer::new(0.1, false);
        assert!(timer.last_run.is_none());

        timer.wait_simple().await;

        assert!(timer.last_run.is_some());
        // 刚运行完，elapsed 应该很小
        let elapsed = timer.last_run.unwrap().elapsed();
        assert!(elapsed < Duration::from_millis(10));
    }

    #[tokio::test]
    async fn test_wait_simple_multiple_times() {
        let mut timer = IntervalTimer::new(0.05, false);
        let start = Instant::now();

        // 等待 3 次
        for _ in 0..3 {
            timer.wait_simple().await;
        }

        let elapsed = start.elapsed();
        // 应该等待至少 150ms (3 * 50ms)
        assert!(elapsed >= Duration::from_millis(150));
        // 但不应该超过太多
        assert!(elapsed < Duration::from_millis(200));
    }

    #[tokio::test]
    async fn test_wait_simple_with_different_intervals() {
        let mut timer = IntervalTimer::new(0.05, false);

        let start = Instant::now();
        timer.wait_simple().await;
        let first_elapsed = start.elapsed();

        // 改变间隔
        timer.set_interval(0.1);

        let start2 = Instant::now();
        timer.wait_simple().await;
        let second_elapsed = start2.elapsed();

        // 第一次应该等待约 50ms
        assert!(first_elapsed >= Duration::from_millis(50));
        assert!(first_elapsed < Duration::from_millis(100));

        // 第二次应该等待约 100ms
        assert!(second_elapsed >= Duration::from_millis(100));
        assert!(second_elapsed < Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_wait_simple_concurrent() {
        // 测试并发等待
        let mut handles = vec![];
        for i in 0..3 {
            let handle = tokio::spawn(async move {
                let mut timer = IntervalTimer::new(0.05, false);
                timer.wait_simple().await;
                i
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        for handle in handles {
            let result = handle.await.unwrap();
            assert!(result < 3);
        }
    }
}
