//! 进程监控功能
//!
//! 提供实时监控进程变化的功能，支持事件回调和增量更新。

use crate::v2::{ProcInfo, Result};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// 进程事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessEvent {
    /// 新进程创建
    Created(i32),
    
    /// 进程退出
    Exited(i32),
    
    /// 进程状态变化（PID, 旧状态, 新状态）
    StateChanged(i32, char, char),
}

/// 进程快照
#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    /// 快照时间
    pub timestamp: Instant,
    
    /// 进程PID集合
    pub pids: HashSet<i32>,
    
    /// 进程状态映射（PID -> 状态）
    pub states: HashMap<i32, char>,
}

impl ProcessSnapshot {
    /// 创建新的进程快照
    pub fn capture(info: &ProcInfo) -> Result<Self> {
        let mut pids = HashSet::new();
        let mut states = HashMap::new();
        
        for process in info.processes()? {
            let pid = process.pid();
            pids.insert(pid);
            
            // 尝试获取进程状态
            if let Ok(state) = process.get::<crate::v2::items::State>() {
                states.insert(pid, state);
            }
        }
        
        Ok(Self {
            timestamp: Instant::now(),
            pids,
            states,
        })
    }
    
    /// 与另一个快照比较，生成事件列表
    pub fn diff(&self, other: &ProcessSnapshot) -> Vec<ProcessEvent> {
        let mut events = Vec::new();
        
        // 检测新创建的进程
        for &pid in &other.pids {
            if !self.pids.contains(&pid) {
                events.push(ProcessEvent::Created(pid));
            }
        }
        
        // 检测退出的进程
        for &pid in &self.pids {
            if !other.pids.contains(&pid) {
                events.push(ProcessEvent::Exited(pid));
            }
        }
        
        // 检测状态变化
        for (&pid, &new_state) in &other.states {
            if let Some(&old_state) = self.states.get(&pid) {
                if old_state != new_state {
                    events.push(ProcessEvent::StateChanged(pid, old_state, new_state));
                }
            }
        }
        
        events
    }
    
    /// 获取进程数量
    pub fn process_count(&self) -> usize {
        self.pids.len()
    }
    
    /// 获取各状态的进程数量
    pub fn state_counts(&self) -> HashMap<char, usize> {
        let mut counts = HashMap::new();
        for &state in self.states.values() {
            *counts.entry(state).or_insert(0) += 1;
        }
        counts
    }
}

/// 进程监控器
pub struct ProcessMonitor {
    /// 进程信息源
    info: ProcInfo,
    
    /// 上一次快照
    last_snapshot: Option<ProcessSnapshot>,
    
    /// 监控间隔
    interval: Duration,
    
    /// 事件回调函数
    callbacks: Vec<Box<dyn FnMut(&ProcessEvent) + Send>>,
}

impl ProcessMonitor {
    /// 创建新的进程监控器
    pub fn new(info: ProcInfo) -> Self {
        Self {
            info,
            last_snapshot: None,
            interval: Duration::from_secs(1),
            callbacks: Vec::new(),
        }
    }
    
    /// 设置监控间隔
    pub fn with_interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }
    
    /// 添加事件回调
    pub fn on_event<F>(mut self, callback: F) -> Self
    where
        F: FnMut(&ProcessEvent) + Send + 'static,
    {
        self.callbacks.push(Box::new(callback));
        self
    }
    
    /// 执行一次监控检查
    pub fn poll(&mut self) -> Result<Vec<ProcessEvent>> {
        let current_snapshot = ProcessSnapshot::capture(&self.info)?;
        
        let events = if let Some(ref last) = self.last_snapshot {
            last.diff(&current_snapshot)
        } else {
            // 第一次快照，所有进程都是新创建的
            current_snapshot.pids.iter()
                .map(|&pid| ProcessEvent::Created(pid))
                .collect()
        };
        
        // 触发回调
        for event in &events {
            for callback in &mut self.callbacks {
                callback(event);
            }
        }
        
        self.last_snapshot = Some(current_snapshot);
        Ok(events)
    }
    
    /// 获取当前快照
    pub fn snapshot(&self) -> Option<&ProcessSnapshot> {
        self.last_snapshot.as_ref()
    }
    
    /// 获取监控间隔
    pub fn interval(&self) -> Duration {
        self.interval
    }
    
    /// 运行监控循环（阻塞）
    pub fn run<F>(&mut self, mut should_stop: F) -> Result<()>
    where
        F: FnMut() -> bool,
    {
        loop {
            if should_stop() {
                break;
            }
            
            self.poll()?;
            std::thread::sleep(self.interval);
        }
        
        Ok(())
    }
    
    /// 运行监控循环指定次数
    pub fn run_for(&mut self, iterations: usize) -> Result<Vec<Vec<ProcessEvent>>> {
        let mut all_events = Vec::new();
        
        for _ in 0..iterations {
            let events = self.poll()?;
            all_events.push(events);
            std::thread::sleep(self.interval);
        }
        
        Ok(all_events)
    }
}

/// 进程监控统计
#[derive(Debug, Clone, Default)]
pub struct MonitorStats {
    /// 总事件数
    pub total_events: usize,
    
    /// 创建事件数
    pub created_count: usize,
    
    /// 退出事件数
    pub exited_count: usize,
    
    /// 状态变化事件数
    pub state_changed_count: usize,
    
    /// 监控持续时间
    pub duration: Duration,
    
    /// 快照次数
    pub snapshot_count: usize,
}

impl MonitorStats {
    /// 创建新的统计对象
    pub fn new() -> Self {
        Self::default()
    }
    
    /// 更新统计信息
    pub fn update(&mut self, events: &[ProcessEvent]) {
        self.total_events += events.len();
        self.snapshot_count += 1;
        
        for event in events {
            match event {
                ProcessEvent::Created(_) => self.created_count += 1,
                ProcessEvent::Exited(_) => self.exited_count += 1,
                ProcessEvent::StateChanged(_, _, _) => self.state_changed_count += 1,
            }
        }
    }
    
    /// 获取平均事件率（事件/秒）
    pub fn event_rate(&self) -> f64 {
        if self.duration.as_secs_f64() > 0.0 {
            self.total_events as f64 / self.duration.as_secs_f64()
        } else {
            0.0
        }
    }
}

/// 进程监控构建器
pub struct MonitorBuilder {
    info: ProcInfo,
    interval: Duration,
    track_state_changes: bool,
}

impl MonitorBuilder {
    /// 创建新的监控构建器
    pub fn new(info: ProcInfo) -> Self {
        Self {
            info,
            interval: Duration::from_secs(1),
            track_state_changes: true,
        }
    }
    
    /// 设置监控间隔
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }
    
    /// 设置是否跟踪状态变化
    pub fn track_state_changes(mut self, track: bool) -> Self {
        self.track_state_changes = track;
        self
    }
    
    /// 构建监控器
    pub fn build(self) -> ProcessMonitor {
        ProcessMonitor::new(self.info).with_interval(self.interval)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_process_snapshot_capture() {
        let info = ProcInfo::new();
        let snapshot = ProcessSnapshot::capture(&info);
        assert!(snapshot.is_ok());
        
        if let Ok(snapshot) = snapshot {
            assert!(snapshot.process_count() > 0);
            assert!(snapshot.pids.contains(&1)); // init进程应该存在
        }
    }
    
    #[test]
    fn test_process_snapshot_diff() {
        let info = ProcInfo::new();
        
        let snapshot1 = ProcessSnapshot::capture(&info).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let snapshot2 = ProcessSnapshot::capture(&info).unwrap();
        
        let events = snapshot1.diff(&snapshot2);
        // 可能有进程创建或退出，events是Vec所以总是 >= 0
        // 只需验证diff方法能正常工作
        let _ = events.len();
    }
    
    #[test]
    fn test_process_monitor_creation() {
        let info = ProcInfo::new();
        let monitor = ProcessMonitor::new(info);
        assert_eq!(monitor.interval(), Duration::from_secs(1));
        assert!(monitor.snapshot().is_none());
    }
    
    #[test]
    fn test_process_monitor_poll() {
        let info = ProcInfo::new();
        let mut monitor = ProcessMonitor::new(info);
        
        let result = monitor.poll();
        assert!(result.is_ok());
        
        if let Ok(events) = result {
            // 第一次poll应该报告所有现有进程为新创建
            assert!(events.len() > 0);
            assert!(monitor.snapshot().is_some());
        }
    }
    
    #[test]
    fn test_process_monitor_with_callback() {
        let info = ProcInfo::new();
        let event_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let event_count_clone = event_count.clone();
        
        let mut monitor = ProcessMonitor::new(info)
            .on_event(move |_event| {
                event_count_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            });
        
        let _ = monitor.poll();
        
        let count = event_count.load(std::sync::atomic::Ordering::SeqCst);
        assert!(count > 0);
    }
    
    #[test]
    fn test_monitor_stats() {
        let mut stats = MonitorStats::new();
        assert_eq!(stats.total_events, 0);
        
        let events = vec![
            ProcessEvent::Created(100),
            ProcessEvent::Exited(200),
            ProcessEvent::StateChanged(300, 'R', 'S'),
        ];
        
        stats.update(&events);
        assert_eq!(stats.total_events, 3);
        assert_eq!(stats.created_count, 1);
        assert_eq!(stats.exited_count, 1);
        assert_eq!(stats.state_changed_count, 1);
    }
    
    #[test]
    fn test_monitor_builder() {
        let info = ProcInfo::new();
        let monitor = MonitorBuilder::new(info)
            .interval(Duration::from_millis(500))
            .track_state_changes(true)
            .build();
        
        assert_eq!(monitor.interval(), Duration::from_millis(500));
    }
}