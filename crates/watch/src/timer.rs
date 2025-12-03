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
    /// 精确等待模式
    ///
    /// 补偿命令执行时间，确保每次执行的间隔尽可能精确。
    ///
    /// # 实现
    ///
    /// 1. 如果是第一次运行（`last_run` 为 None），等待完整的 `interval` 时间
    /// 2. 否则，计算自上次运行以来的时间
    /// 3. 如果已经超过间隔时间，立即返回（不等待）
    /// 4. 否则，等待剩余时间（interval - elapsed）
    /// 5. 更新 `last_run` 为当前时间
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// # async fn example() {
    /// let mut timer = IntervalTimer::new(2.0, true);
    ///
    /// // 第一次等待 2 秒
    /// timer.wait_precise().await;
    ///
    /// // 模拟命令执行耗时 0.5 秒
    /// tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    ///
    /// // 第二次只等待 1.5 秒（补偿执行时间）
    /// timer.wait_precise().await;
    /// # }
    /// ```
    pub async fn wait_precise(&mut self) {
        match self.last_run {
            None => {
                // 第一次运行，等待完整间隔
                tokio::time::sleep(self.interval).await;
                self.last_run = Some(Instant::now());
            }
            Some(last) => {
                let elapsed = last.elapsed();
                
                if elapsed >= self.interval {
                    // 已经超时，立即返回
                    self.last_run = Some(Instant::now());
                } else {
                    // 等待剩余时间
                    let remaining = self.interval - elapsed;
                    tokio::time::sleep(remaining).await;
                    self.last_run = Some(Instant::now());
                }
            }
        }
    }
    /// 主等待方法
    ///
    /// 根据配置的模式自动选择等待方式。
    ///
    /// # 实现
    ///
    /// - 如果 `precise` 为 `true`，调用 [`wait_precise()`](Self::wait_precise)
    /// - 如果 `precise` 为 `false`，调用 [`wait_simple()`](Self::wait_simple)
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// # async fn example() {
    /// // 简单模式
    /// let mut timer = IntervalTimer::new(2.0, false);
    /// timer.wait_next().await; // 调用 wait_simple()
    ///
    /// // 精确模式
    /// let mut timer_precise = IntervalTimer::new(2.0, true);
    /// timer_precise.wait_next().await; // 调用 wait_precise()
    /// # }
    /// ```
    pub async fn wait_next(&mut self) {
        if self.precise {
            self.wait_precise().await;
        } else {
            self.wait_simple().await;
        }
    }

    /// 获取自上次运行以来的时间
    ///
    /// # 返回值
    ///
    /// - `Some(Duration)`: 如果已经运行过，返回自上次运行以来的时间
    /// - `None`: 如果还没有运行过（`last_run` 为 None）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    ///
    /// # async fn example() {
    /// let mut timer = IntervalTimer::new(2.0, false);
    ///
    /// // 第一次运行前
    /// assert!(timer.elapsed().is_none());
    ///
    /// // 运行一次
    /// timer.wait_next().await;
    ///
    /// // 现在可以获取经过的时间
    /// if let Some(elapsed) = timer.elapsed() {
    ///     println!("自上次运行以来: {:?}", elapsed);
    /// }
    /// # }
    /// ```
    pub fn elapsed(&self) -> Option<Duration> {
        self.last_run.map(|instant| instant.elapsed())
    }

    /// 获取距离下次运行的剩余时间
    ///
    /// # 返回值
    ///
    /// - `Some(Duration)`: 如果已经运行过，返回距离下次运行的剩余时间
    ///   - 如果已经超时，返回 `Duration::ZERO`
    /// - `None`: 如果还没有运行过（`last_run` 为 None）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use watch::timer::IntervalTimer;
    /// use std::time::Duration;
    ///
    /// # async fn example() {
    /// let mut timer = IntervalTimer::new(2.0, false);
    ///
    /// // 第一次运行前
    /// assert!(timer.next_run_in().is_none());
    ///
    /// // 运行一次
    /// timer.wait_next().await;
    ///
    /// // 立即检查，应该接近 interval
    /// if let Some(remaining) = timer.next_run_in() {
    ///     println!("距离下次运行: {:?}", remaining);
    /// }
    ///
    /// // 等待一段时间后
    /// tokio::time::sleep(Duration::from_secs(1)).await;
    /// if let Some(remaining) = timer.next_run_in() {
    ///     println!("距离下次运行: {:?}", remaining);
    /// }
    /// # }
    /// ```
    pub fn next_run_in(&self) -> Option<Duration> {
        self.last_run.map(|instant| {
            let elapsed = instant.elapsed();
            if elapsed >= self.interval {
                Duration::ZERO
            } else {
                self.interval - elapsed
            }
        })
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

    // Task 6.3 测试
    #[tokio::test]
    async fn test_wait_precise_first_run() {
        let mut timer = IntervalTimer::new(0.1, true);
        let start = Instant::now();

        timer.wait_precise().await;

        let elapsed = start.elapsed();
        // 第一次运行应该等待完整间隔
        assert!(elapsed >= Duration::from_millis(100));
        assert!(elapsed < Duration::from_millis(150));
        assert!(timer.last_run.is_some());
    }

    #[tokio::test]
    async fn test_wait_precise_compensates_execution_time() {
        let mut timer = IntervalTimer::new(0.2, true);
        
        // 第一次等待
        timer.wait_precise().await;
        let first_run = timer.last_run.unwrap();
        
        // 模拟命令执行耗时 50ms
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        let start = Instant::now();
        // 第二次等待应该补偿执行时间
        timer.wait_precise().await;
        let wait_time = start.elapsed();
        
        // 应该只等待约 150ms (200ms - 50ms)
        assert!(wait_time >= Duration::from_millis(140));
        assert!(wait_time < Duration::from_millis(180));
        
        // 总时间应该接近 200ms
        let total_elapsed = first_run.elapsed();
        assert!(total_elapsed >= Duration::from_millis(190));
        assert!(total_elapsed < Duration::from_millis(230));
    }

    #[tokio::test]
    async fn test_wait_precise_no_wait_when_overtime() {
        let mut timer = IntervalTimer::new(0.1, true);
        
        // 第一次等待
        timer.wait_precise().await;
        
        // 模拟命令执行耗时超过间隔（150ms > 100ms）
        tokio::time::sleep(Duration::from_millis(150)).await;
        
        let start = Instant::now();
        // 第二次等待应该立即返回
        timer.wait_precise().await;
        let wait_time = start.elapsed();
        
        // 应该几乎不等待（允许 10ms 误差）
        assert!(wait_time < Duration::from_millis(10));
    }

    #[tokio::test]
    async fn test_wait_precise_multiple_cycles() {
        let mut timer = IntervalTimer::new(0.1, true);
        let start = Instant::now();
        
        // 执行 3 个周期
        for _ in 0..3 {
            timer.wait_precise().await;
            // 模拟命令执行耗时 20ms
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        
        let total_elapsed = start.elapsed();
        // 总时间应该接近 3 * 100ms = 300ms
        // （每次等待约 80ms + 执行 20ms = 100ms）
        assert!(total_elapsed >= Duration::from_millis(290));
        assert!(total_elapsed < Duration::from_millis(340));
    }

    #[tokio::test]
    async fn test_wait_precise_updates_last_run() {
        let mut timer = IntervalTimer::new(0.1, true);
        
        timer.wait_precise().await;
        let first_last_run = timer.last_run.unwrap();
        
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        timer.wait_precise().await;
        let second_last_run = timer.last_run.unwrap();
        
        // last_run 应该被更新
        assert!(second_last_run > first_last_run);
        
        // 两次 last_run 之间的时间应该接近 interval
        let diff = second_last_run.duration_since(first_last_run);
        assert!(diff >= Duration::from_millis(90));
        assert!(diff < Duration::from_millis(130));
    }

    #[tokio::test]
    async fn test_wait_precise_with_varying_execution_times() {
        let mut timer = IntervalTimer::new(0.15, true);
        let start = Instant::now();
        
        // 第一次：执行时间 30ms
        timer.wait_precise().await;
        tokio::time::sleep(Duration::from_millis(30)).await;
        
        // 第二次：执行时间 50ms
        timer.wait_precise().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        // 第三次：执行时间 20ms
        timer.wait_precise().await;
        
        let total_elapsed = start.elapsed();
        // 总时间应该接近 3 * 150ms = 450ms
        assert!(total_elapsed >= Duration::from_millis(440));
        assert!(total_elapsed < Duration::from_millis(490));
    }

    #[tokio::test]
    async fn test_wait_precise_vs_simple() {
        // 比较精确模式和简单模式的差异
        let mut precise_timer = IntervalTimer::new(0.1, true);
        let mut simple_timer = IntervalTimer::new(0.1, false);
        
        let precise_start = Instant::now();
        for _ in 0..3 {
            precise_timer.wait_precise().await;
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        let precise_total = precise_start.elapsed();
        
        let simple_start = Instant::now();
        for _ in 0..3 {
            simple_timer.wait_simple().await;
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        let simple_total = simple_start.elapsed();
        
        // 精确模式应该接近 300ms (3 * 100ms)
        assert!(precise_total >= Duration::from_millis(290));
        assert!(precise_total < Duration::from_millis(360));
        
        // 简单模式应该接近 390ms (3 * (100ms + 30ms))
        assert!(simple_total >= Duration::from_millis(380));
        assert!(simple_total < Duration::from_millis(450));
        
        // 简单模式应该比精确模式慢
        assert!(simple_total > precise_total);
    }

    #[tokio::test]
    async fn test_wait_precise_interval_change() {
        let mut timer = IntervalTimer::new(0.1, true);
        
        // 第一次等待
        timer.wait_precise().await;
        tokio::time::sleep(Duration::from_millis(30)).await;
        
        // 改变间隔
        timer.set_interval(0.15);
        
        let start = Instant::now();
        timer.wait_precise().await;
        let wait_time = start.elapsed();
        
        // 应该根据新的间隔计算等待时间
        // 已经过了 30ms，新间隔是 150ms，但是 last_run 是基于旧间隔的
        // 所以应该等待接近 150ms - 30ms = 120ms
        assert!(wait_time >= Duration::from_millis(110));
        assert!(wait_time < Duration::from_millis(160));
    }

    // Task 6.4 测试
    #[tokio::test]
    async fn test_wait_next_simple_mode() {
        let mut timer = IntervalTimer::new(0.1, false);
        let start = Instant::now();

        timer.wait_next().await;

        let elapsed = start.elapsed();
        // 简单模式应该等待完整间隔
        assert!(elapsed >= Duration::from_millis(100));
        assert!(elapsed < Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_wait_next_precise_mode() {
        let mut timer = IntervalTimer::new(0.1, true);
        let start = Instant::now();

        timer.wait_next().await;

        let elapsed = start.elapsed();
        // 精确模式第一次也应该等待完整间隔
        assert!(elapsed >= Duration::from_millis(100));
        assert!(elapsed < Duration::from_millis(150));
    }

    #[tokio::test]
    async fn test_wait_next_mode_switch() {
        let mut timer = IntervalTimer::new(0.1, false);
        
        // 简单模式
        let start1 = Instant::now();
        timer.wait_next().await;
        let elapsed1 = start1.elapsed();
        
        // 切换到精确模式
        timer.set_precise(true);
        tokio::time::sleep(Duration::from_millis(30)).await;
        
        let start2 = Instant::now();
        timer.wait_next().await;
        let elapsed2 = start2.elapsed();
        
        // 第一次（简单模式）应该等待约 100ms
        assert!(elapsed1 >= Duration::from_millis(100));
        assert!(elapsed1 < Duration::from_millis(150));
        
        // 第二次（精确模式）应该补偿执行时间，等待约 70ms
        assert!(elapsed2 >= Duration::from_millis(60));
        assert!(elapsed2 < Duration::from_millis(100));
    }

    #[tokio::test]
    async fn test_wait_next_consistent_behavior() {
        // 测试 wait_next 与直接调用 wait_simple/wait_precise 的行为一致
        let mut timer1 = IntervalTimer::new(0.1, false);
        let mut timer2 = IntervalTimer::new(0.1, false);
        
        let start1 = Instant::now();
        timer1.wait_next().await;
        let elapsed1 = start1.elapsed();
        
        let start2 = Instant::now();
        timer2.wait_simple().await;
        let elapsed2 = start2.elapsed();
        
        // 两者应该花费相近的时间（允许 20ms 误差）
        let diff = if elapsed1 > elapsed2 {
            elapsed1 - elapsed2
        } else {
            elapsed2 - elapsed1
        };
        assert!(diff < Duration::from_millis(20));
    }

    // Task 6.5 测试
    #[test]
    fn test_elapsed_before_first_run() {
        let timer = IntervalTimer::new(2.0, false);
        // 第一次运行前应该返回 None
        assert!(timer.elapsed().is_none());
    }

    #[tokio::test]
    async fn test_elapsed_after_run() {
        let mut timer = IntervalTimer::new(0.1, false);
        
        // 运行一次
        timer.wait_next().await;
        
        // 立即检查，应该接近 0
        let elapsed = timer.elapsed().unwrap();
        assert!(elapsed < Duration::from_millis(10));
        
        // 等待一段时间
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        // 再次检查，应该接近 50ms
        let elapsed = timer.elapsed().unwrap();
        assert!(elapsed >= Duration::from_millis(45));
        assert!(elapsed < Duration::from_millis(60));
    }

    #[test]
    fn test_next_run_in_before_first_run() {
        let timer = IntervalTimer::new(2.0, false);
        // 第一次运行前应该返回 None
        assert!(timer.next_run_in().is_none());
    }

    #[tokio::test]
    async fn test_next_run_in_after_run() {
        let mut timer = IntervalTimer::new(0.2, false);
        
        // 运行一次
        timer.wait_next().await;
        
        // 立即检查，应该接近完整间隔（200ms）
        let next_run = timer.next_run_in().unwrap();
        assert!(next_run >= Duration::from_millis(190));
        assert!(next_run <= Duration::from_millis(200));
        
        // 等待一段时间
        tokio::time::sleep(Duration::from_millis(100)).await;
        
        // 再次检查，应该接近 100ms
        let next_run = timer.next_run_in().unwrap();
        assert!(next_run >= Duration::from_millis(90));
        assert!(next_run < Duration::from_millis(110));
    }

    #[tokio::test]
    async fn test_next_run_in_after_interval_passed() {
        let mut timer = IntervalTimer::new(0.1, false);
        
        // 运行一次
        timer.wait_next().await;
        
        // 等待超过间隔时间
        tokio::time::sleep(Duration::from_millis(150)).await;
        
        // 应该返回 0，因为已经超过了下次运行时间
        let next_run = timer.next_run_in().unwrap();
        assert_eq!(next_run, Duration::ZERO);
    }

    #[tokio::test]
    async fn test_elapsed_and_next_run_in_consistency() {
        let mut timer = IntervalTimer::new(0.2, false);
        
        // 运行一次
        timer.wait_next().await;
        
        // 等待一段时间
        tokio::time::sleep(Duration::from_millis(80)).await;
        
        // elapsed + next_run_in 应该接近 interval
        let elapsed = timer.elapsed().unwrap();
        let next_run = timer.next_run_in().unwrap();
        let total = elapsed + next_run;
        
        // 总和应该接近 200ms（允许一些误差）
        assert!(total >= Duration::from_millis(190));
        assert!(total <= Duration::from_millis(210));
    }
}
