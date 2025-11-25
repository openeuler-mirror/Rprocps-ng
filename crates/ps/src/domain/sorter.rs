//! 进程排序器

use super::Process;
use std::cmp::Ordering;

/// 进程排序器 trait
pub trait ProcessSorter: Send + Sync {
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}

/// 按 PID 排序
pub struct PidSorter {
    pub descending: bool,
}

impl ProcessSorter for PidSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.pid.cmp(&b.pid);
        if self.descending { ord.reverse() } else { ord }
    }
}

/// 按 CPU 使用率排序
pub struct CpuSorter {
    pub descending: bool,
}

impl ProcessSorter for CpuSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.cpu_percent.partial_cmp(&b.cpu_percent)
            .unwrap_or(Ordering::Equal);
        if self.descending { ord.reverse() } else { ord }
    }
}

/// 按内存使用排序
pub struct MemorySorter {
    pub descending: bool,
}

impl ProcessSorter for MemorySorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.rss.cmp(&b.rss);
        if self.descending { ord.reverse() } else { ord }
    }
}

/// 组合排序器
pub struct CompositeSorter {
    pub sorters: Vec<Box<dyn ProcessSorter>>,
}

impl ProcessSorter for CompositeSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        for sorter in &self.sorters {
            match sorter.compare(a, b) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        Ordering::Equal
    }
}