//! 进程排序器
//!
//! 提供各种进程排序策略，支持多键排序。

use super::Process;
use crate::config::{SortConfig, SortField};
use std::cmp::Ordering;

/// 进程排序器 trait
pub trait ProcessSorter: Send + Sync {
    /// 比较两个进程
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}

/// 从配置创建排序器
pub fn create_sorter(config: &SortConfig) -> Box<dyn ProcessSorter> {
    if config.keys.is_empty() {
        // 默认按 PID 排序
        return Box::new(PidSorter { descending: false });
    }

    if config.keys.len() == 1 {
        // 单键排序
        let spec = &config.keys[0];
        return create_single_sorter(&spec.field, spec.descending);
    }

    // 多键排序
    let sorters: Vec<Box<dyn ProcessSorter>> = config
        .keys
        .iter()
        .map(|spec| create_single_sorter(&spec.field, spec.descending))
        .collect();

    Box::new(CompositeSorter { sorters })
}

/// 创建单个排序器
fn create_single_sorter(field: &SortField, descending: bool) -> Box<dyn ProcessSorter> {
    match field {
        SortField::Pid => Box::new(PidSorter { descending }),
        SortField::Ppid => Box::new(PpidSorter { descending }),
        SortField::Cpu => Box::new(CpuSorter { descending }),
        SortField::Memory => Box::new(MemorySorter { descending }),
        SortField::Time => Box::new(TimeSorter { descending }),
        SortField::Command => Box::new(CommandSorter { descending }),
        SortField::User => Box::new(UserSorter { descending }),
        SortField::Custom(name) => Box::new(CustomSorter {
            field: name.clone(),
            descending,
        }),
    }
}

/// 按 PID 排序
pub struct PidSorter {
    pub descending: bool,
}

impl ProcessSorter for PidSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.pid.cmp(&b.pid);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按 PPID 排序
pub struct PpidSorter {
    pub descending: bool,
}

impl ProcessSorter for PpidSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.ppid.cmp(&b.ppid);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按 CPU 使用率排序
pub struct CpuSorter {
    pub descending: bool,
}

impl ProcessSorter for CpuSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a
            .cpu_percent
            .partial_cmp(&b.cpu_percent)
            .unwrap_or(Ordering::Equal);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按内存使用排序
pub struct MemorySorter {
    pub descending: bool,
}

impl ProcessSorter for MemorySorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.rss.cmp(&b.rss);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按 CPU 时间排序
pub struct TimeSorter {
    pub descending: bool,
}

impl ProcessSorter for TimeSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.cpu_time.cmp(&b.cpu_time);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按命令名排序
pub struct CommandSorter {
    pub descending: bool,
}

impl ProcessSorter for CommandSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.comm.cmp(&b.comm);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 按用户名排序
pub struct UserSorter {
    pub descending: bool,
}

impl ProcessSorter for UserSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.user.cmp(&b.user);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 自定义字段排序
pub struct CustomSorter {
    pub field: String,
    pub descending: bool,
}

impl ProcessSorter for CustomSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        // 对于自定义字段，默认按 PID 排序
        let ord = a.pid.cmp(&b.pid);
        if self.descending {
            ord.reverse()
        } else {
            ord
        }
    }
}

/// 组合排序器（多键排序）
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

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_process(
        pid: i32,
        ppid: i32,
        cpu: f64,
        rss: u64,
        time: u64,
        comm: &str,
    ) -> Process {
        Process {
            pid,
            ppid,
            cpu_percent: cpu,
            rss,
            cpu_time: time,
            comm: comm.to_string(),
            ..Process::default()
        }
    }

    #[test]
    fn test_pid_sorter_ascending() {
        let sorter = PidSorter { descending: false };
        let p1 = create_test_process(1, 0, 0.0, 0, 0, "init");
        let p2 = create_test_process(2, 1, 0.0, 0, 0, "bash");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
        assert_eq!(sorter.compare(&p1, &p1), Ordering::Equal);
    }

    #[test]
    fn test_pid_sorter_descending() {
        let sorter = PidSorter { descending: true };
        let p1 = create_test_process(1, 0, 0.0, 0, 0, "init");
        let p2 = create_test_process(2, 1, 0.0, 0, 0, "bash");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Greater);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Less);
    }

    #[test]
    fn test_cpu_sorter() {
        let sorter = CpuSorter { descending: true };
        let p1 = create_test_process(1, 0, 10.5, 0, 0, "high");
        let p2 = create_test_process(2, 0, 5.2, 0, 0, "low");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less); // 降序，高的在前
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
    }

    #[test]
    fn test_memory_sorter() {
        let sorter = MemorySorter { descending: false };
        let p1 = create_test_process(1, 0, 0.0, 1024, 0, "small");
        let p2 = create_test_process(2, 0, 0.0, 2048, 0, "large");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
    }

    #[test]
    fn test_time_sorter() {
        let sorter = TimeSorter { descending: false };
        let p1 = create_test_process(1, 0, 0.0, 0, 100, "short");
        let p2 = create_test_process(2, 0, 0.0, 0, 200, "long");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
    }

    #[test]
    fn test_command_sorter() {
        let sorter = CommandSorter { descending: false };
        let p1 = create_test_process(1, 0, 0.0, 0, 0, "aaa");
        let p2 = create_test_process(2, 0, 0.0, 0, 0, "bbb");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
    }

    #[test]
    fn test_composite_sorter() {
        let sorter = CompositeSorter {
            sorters: vec![
                Box::new(CpuSorter { descending: true }),
                Box::new(PidSorter { descending: false }),
            ],
        };

        let p1 = create_test_process(1, 0, 10.0, 0, 0, "a");
        let p2 = create_test_process(2, 0, 10.0, 0, 0, "b");
        let p3 = create_test_process(3, 0, 5.0, 0, 0, "c");

        // p1 和 p2 CPU 相同，按 PID 排序
        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);

        // p1 CPU 高于 p3
        assert_eq!(sorter.compare(&p1, &p3), Ordering::Less);
        assert_eq!(sorter.compare(&p3, &p1), Ordering::Greater);
    }

    #[test]
    fn test_ppid_sorter() {
        let sorter = PpidSorter { descending: false };
        let p1 = create_test_process(10, 1, 0.0, 0, 0, "child1");
        let p2 = create_test_process(20, 2, 0.0, 0, 0, "child2");

        assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
        assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
    }
}
