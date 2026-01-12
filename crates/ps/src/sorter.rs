//! 进程排序模块
//!
//! 本模块负责对进程列表进行排序。

use crate::types::{FormatSpecifier, ProcessInfo, SortKey};

/// 进程排序器
pub struct Sorter {
    keys: Vec<SortKey>,
}

impl Sorter {
    /// 创建新的排序器
    pub fn new(keys: Vec<SortKey>) -> Self {
        Self { keys }
    }

    /// 排序进程列表
    ///
    /// 使用稳定排序，保持相等元素的原有顺序
    pub fn sort(&self, processes: &mut [ProcessInfo]) {
        if self.keys.is_empty() {
            return;
        }

        processes.sort_by(|a, b| self.compare(a, b));
    }

    /// 比较两个进程
    fn compare(&self, a: &ProcessInfo, b: &ProcessInfo) -> std::cmp::Ordering {
        for key in &self.keys {
            let ordering = self.compare_by_field(a, b, &key.field);
            let ordering = if key.descending {
                ordering.reverse()
            } else {
                ordering
            };

            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        }

        std::cmp::Ordering::Equal
    }

    /// 按指定字段比较两个进程
    fn compare_by_field(
        &self,
        a: &ProcessInfo,
        b: &ProcessInfo,
        field: &FormatSpecifier,
    ) -> std::cmp::Ordering {
        match field {
            FormatSpecifier::Pid => a.pid.cmp(&b.pid),
            FormatSpecifier::Ppid => a.ppid.cmp(&b.ppid),
            FormatSpecifier::Pgid => a.pgid.cmp(&b.pgid),
            FormatSpecifier::Sid => a.sid.cmp(&b.sid),
            FormatSpecifier::Uid | FormatSpecifier::Euid | FormatSpecifier::Ruid => {
                a.uid.cmp(&b.uid)
            }
            FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                a.user.cmp(&b.user)
            }
            FormatSpecifier::Gid | FormatSpecifier::Egid | FormatSpecifier::Rgid => {
                a.gid.cmp(&b.gid)
            }
            FormatSpecifier::Group | FormatSpecifier::Egroup | FormatSpecifier::Rgroup => {
                a.group.cmp(&b.group)
            }
            FormatSpecifier::Tty => a.tty_name.cmp(&b.tty_name),
            FormatSpecifier::Stat | FormatSpecifier::State => {
                (a.state as u8).cmp(&(b.state as u8))
            }
            FormatSpecifier::Time => a.cpu_time.cmp(&b.cpu_time),
            FormatSpecifier::Stime | FormatSpecifier::Etime => a.start_time.cmp(&b.start_time),
            FormatSpecifier::Comm | FormatSpecifier::Args => a.comm.cmp(&b.comm),
            FormatSpecifier::Pcpu => a.cpu_percent.partial_cmp(&b.cpu_percent).unwrap_or(std::cmp::Ordering::Equal),
            FormatSpecifier::Pmem => a.mem_percent.partial_cmp(&b.mem_percent).unwrap_or(std::cmp::Ordering::Equal),
            FormatSpecifier::Vsz => a.vsize.cmp(&b.vsize),
            FormatSpecifier::Rss | FormatSpecifier::Sz => a.rss.cmp(&b.rss),
            FormatSpecifier::Nice => a.nice.cmp(&b.nice),
            FormatSpecifier::Pri => a.priority.cmp(&b.priority),
            FormatSpecifier::Nlwp => a.num_threads.cmp(&b.num_threads),
            FormatSpecifier::Lwp => a.lwp.cmp(&b.lwp),
            FormatSpecifier::Flags | FormatSpecifier::C => a.flags.cmp(&b.flags),
            _ => std::cmp::Ordering::Equal,
        }
    }
}

impl Default for Sorter {
    fn default() -> Self {
        Self::new(vec![])
    }
}
