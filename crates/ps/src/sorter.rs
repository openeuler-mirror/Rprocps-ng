//! 进程排序模块
//!
//! 本模块负责对进程列表进行排序。
//!
//! # 功能
//!
//! - 支持多级排序（多个排序键按顺序应用）
//! - 支持升序和降序排序
//! - 使用稳定排序算法，保持相等元素的原有相对顺序
//!
//! # 支持的排序键
//!
//! - `pid`: 按进程 ID 排序
//! - `ppid`: 按父进程 ID 排序
//! - `uid`, `user`: 按用户排序
//! - `gid`, `group`: 按组排序
//! - `pcpu`, `%cpu`: 按 CPU 使用率排序
//! - `pmem`, `%mem`: 按内存使用率排序
//! - `vsz`: 按虚拟内存大小排序
//! - `rss`: 按常驻内存大小排序
//! - `time`, `cputime`: 按 CPU 时间排序
//! - `start`, `stime`: 按启动时间排序
//! - `comm`, `cmd`: 按命令名排序
//! - `tty`: 按终端排序
//! - `stat`: 按状态排序
//! - `nice`, `ni`: 按 nice 值排序
//! - `pri`: 按优先级排序
//!
//! # 示例
//!
//! ```ignore
//! use ps::sorter::Sorter;
//! use ps::types::{SortKey, FormatSpecifier};
//!
//! // 创建按 CPU 使用率降序排序的排序器
//! let keys = vec![SortKey::descending(FormatSpecifier::Pcpu)];
//! let sorter = Sorter::new(keys);
//!
//! // 排序进程列表
//! let mut processes = vec![/* ... */];
//! sorter.sort(&mut processes);
//! ```

use std::cmp::Ordering;

use crate::types::{FormatSpecifier, ProcessInfo, SortKey};

/// 进程排序器
///
/// 根据指定的排序键对进程列表进行排序。
/// 支持多级排序，按排序键的顺序依次比较。
/// 使用稳定排序算法，相等元素保持原有相对顺序。
#[derive(Debug, Clone)]
pub struct Sorter {
    /// 排序键列表，按优先级从高到低排列
    keys: Vec<SortKey>,
}

impl Sorter {
    /// 创建新的排序器
    ///
    /// # 参数
    ///
    /// * `keys` - 排序键列表，按优先级从高到低排列
    ///
    /// # 示例
    ///
    /// ```ignore
    /// let sorter = Sorter::new(vec![
    ///     SortKey::descending(FormatSpecifier::Pcpu),
    ///     SortKey::ascending(FormatSpecifier::Pid),
    /// ]);
    /// ```
    pub fn new(keys: Vec<SortKey>) -> Self {
        Self { keys }
    }

    /// 获取排序键列表
    pub fn keys(&self) -> &[SortKey] {
        &self.keys
    }

    /// 检查是否有排序键
    pub fn has_keys(&self) -> bool {
        !self.keys.is_empty()
    }

    /// 排序进程列表
    ///
    /// 使用稳定排序算法，保持相等元素的原有顺序。
    /// 如果没有排序键，则不进行任何操作。
    ///
    /// # 参数
    ///
    /// * `processes` - 要排序的进程列表（原地排序）
    pub fn sort(&self, processes: &mut [ProcessInfo]) {
        if self.keys.is_empty() {
            return;
        }

        // 使用稳定排序，保持相等元素的原有相对顺序
        // Rust 的 sort_by 是稳定排序
        processes.sort_by(|a, b| self.compare(a, b));
    }

    /// 比较两个进程
    ///
    /// 按排序键的顺序依次比较，直到找到不相等的结果。
    /// 如果所有排序键都相等，则返回 Equal。
    fn compare(&self, a: &ProcessInfo, b: &ProcessInfo) -> Ordering {
        for key in &self.keys {
            let ordering = self.compare_by_field(a, b, &key.field);
            let ordering = if key.descending {
                ordering.reverse()
            } else {
                ordering
            };

            if ordering != Ordering::Equal {
                return ordering;
            }
        }

        Ordering::Equal
    }

    /// 按指定字段比较两个进程
    ///
    /// 根据字段类型选择合适的比较方式：
    /// - 数值类型：直接比较
    /// - 字符串类型：字典序比较
    /// - 浮点类型：使用 partial_cmp，NaN 视为相等
    fn compare_by_field(
        &self,
        a: &ProcessInfo,
        b: &ProcessInfo,
        field: &FormatSpecifier,
    ) -> Ordering {
        match field {
            // 基本 ID 字段
            FormatSpecifier::Pid => a.pid.cmp(&b.pid),
            FormatSpecifier::Ppid => a.ppid.cmp(&b.ppid),
            FormatSpecifier::Pgid => a.pgid.cmp(&b.pgid),
            FormatSpecifier::Sid => a.sid.cmp(&b.sid),
            FormatSpecifier::Tpgid => a.tpgid.cmp(&b.tpgid),

            // 用户 ID 字段
            FormatSpecifier::Uid => a.uid.cmp(&b.uid),
            FormatSpecifier::Euid => a.euid.cmp(&b.euid),
            FormatSpecifier::Ruid => a.uid.cmp(&b.uid), // ruid 使用 uid 字段

            // 用户名字段
            FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Fuser => {
                a.user.cmp(&b.user)
            }
            FormatSpecifier::Ruser => a.ruser.cmp(&b.ruser),

            // 组 ID 字段
            FormatSpecifier::Gid => a.gid.cmp(&b.gid),
            FormatSpecifier::Egid => a.egid.cmp(&b.egid),
            FormatSpecifier::Rgid => a.gid.cmp(&b.gid), // rgid 使用 gid 字段

            // 组名字段
            FormatSpecifier::Group | FormatSpecifier::Egroup => a.group.cmp(&b.group),
            FormatSpecifier::Rgroup => a.rgroup.cmp(&b.rgroup),

            // 终端
            FormatSpecifier::Tty => a.tty_name.cmp(&b.tty_name),

            // 状态
            FormatSpecifier::Stat | FormatSpecifier::State => (a.state as u8).cmp(&(b.state as u8)),

            // 时间字段
            FormatSpecifier::Time => a.cpu_time.cmp(&b.cpu_time),
            FormatSpecifier::Stime | FormatSpecifier::Start => a.start_time.cmp(&b.start_time),
            FormatSpecifier::Etime => {
                // etime 是运行时间，启动时间越早，运行时间越长
                // 所以按 start_time 升序排序等于按 etime 降序排序
                a.start_time.cmp(&b.start_time)
            }

            // 命令字段
            FormatSpecifier::Comm | FormatSpecifier::Cmd => a.comm.cmp(&b.comm),
            FormatSpecifier::Args | FormatSpecifier::CmdFull => {
                let a_cmd = a.cmdline_string();
                let b_cmd = b.cmdline_string();
                a_cmd.cmp(&b_cmd)
            }

            // CPU 和内存使用率（浮点数）
            FormatSpecifier::Pcpu => a
                .cpu_percent
                .partial_cmp(&b.cpu_percent)
                .unwrap_or(Ordering::Equal),
            FormatSpecifier::Pmem => a
                .mem_percent
                .partial_cmp(&b.mem_percent)
                .unwrap_or(Ordering::Equal),

            // 内存大小
            FormatSpecifier::Vsz => a.vsize.cmp(&b.vsize),
            FormatSpecifier::Rss => a.rss.cmp(&b.rss),
            FormatSpecifier::Sz => {
                // sz 是以页为单位的大小，这里用 rss 近似
                a.rss.cmp(&b.rss)
            }

            // 优先级相关
            FormatSpecifier::Nice => a.nice.cmp(&b.nice),
            FormatSpecifier::Pri => a.priority.cmp(&b.priority),

            // 线程相关
            FormatSpecifier::Nlwp => a.num_threads.cmp(&b.num_threads),
            FormatSpecifier::Lwp => a.lwp.cmp(&b.lwp),

            // 其他字段
            FormatSpecifier::Wchan => a.wchan.cmp(&b.wchan),
            FormatSpecifier::Flags => a.flags.cmp(&b.flags),
            FormatSpecifier::C => {
                // C 是 CPU 使用率的整数表示
                let a_c = a.cpu_percent as u32;
                let b_c = b.cpu_percent as u32;
                a_c.cmp(&b_c)
            }
            FormatSpecifier::Psr => a.processor.cmp(&b.processor),
            FormatSpecifier::Cls => a.policy.cmp(&b.policy),
            FormatSpecifier::Addr => {
                // addr 字段通常不用于排序，返回相等
                Ordering::Equal
            }
            // 信号掩码字段
            FormatSpecifier::Pending => a.sig_pending.cmp(&b.sig_pending),
            FormatSpecifier::Blocked => a.sig_blocked.cmp(&b.sig_blocked),
            FormatSpecifier::Ignored => a.sig_ignored.cmp(&b.sig_ignored),
            FormatSpecifier::Caught => a.sig_caught.cmp(&b.sig_caught),
            // 虚拟内存字段
            FormatSpecifier::Majflt => a.majflt.cmp(&b.majflt),
            FormatSpecifier::Trs => a.trs.cmp(&b.trs),
            FormatSpecifier::Drs => a.drs.cmp(&b.drs),
            // 容器字段
            FormatSpecifier::Ctid => a.container_id.cmp(&b.container_id),
            FormatSpecifier::Pod => a.pod_name.cmp(&b.pod_name),
            FormatSpecifier::Ns => a.namespace.cmp(&b.namespace),
        }
    }
}

impl Default for Sorter {
    fn default() -> Self {
        Self::new(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ProcessState;

    fn create_test_process(pid: i32, cpu_percent: f64, rss: u64, comm: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            cpu_percent,
            rss,
            comm: comm.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn test_sort_by_pid_ascending() {
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Pid)]);
        let mut processes = vec![
            create_test_process(3, 0.0, 0, "c"),
            create_test_process(1, 0.0, 0, "a"),
            create_test_process(2, 0.0, 0, "b"),
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].pid, 1);
        assert_eq!(processes[1].pid, 2);
        assert_eq!(processes[2].pid, 3);
    }

    #[test]
    fn test_sort_by_pid_descending() {
        let sorter = Sorter::new(vec![SortKey::descending(FormatSpecifier::Pid)]);
        let mut processes = vec![
            create_test_process(1, 0.0, 0, "a"),
            create_test_process(3, 0.0, 0, "c"),
            create_test_process(2, 0.0, 0, "b"),
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].pid, 3);
        assert_eq!(processes[1].pid, 2);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_by_cpu_percent() {
        let sorter = Sorter::new(vec![SortKey::descending(FormatSpecifier::Pcpu)]);
        let mut processes = vec![
            create_test_process(1, 10.0, 0, "a"),
            create_test_process(2, 50.0, 0, "b"),
            create_test_process(3, 30.0, 0, "c"),
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].pid, 2); // 50%
        assert_eq!(processes[1].pid, 3); // 30%
        assert_eq!(processes[2].pid, 1); // 10%
    }

    #[test]
    fn test_sort_by_rss() {
        let sorter = Sorter::new(vec![SortKey::descending(FormatSpecifier::Rss)]);
        let mut processes = vec![
            create_test_process(1, 0.0, 1000, "a"),
            create_test_process(2, 0.0, 5000, "b"),
            create_test_process(3, 0.0, 3000, "c"),
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].pid, 2); // 5000
        assert_eq!(processes[1].pid, 3); // 3000
        assert_eq!(processes[2].pid, 1); // 1000
    }

    #[test]
    fn test_sort_by_comm() {
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Comm)]);
        let mut processes = vec![
            create_test_process(1, 0.0, 0, "zsh"),
            create_test_process(2, 0.0, 0, "bash"),
            create_test_process(3, 0.0, 0, "fish"),
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].comm, "bash");
        assert_eq!(processes[1].comm, "fish");
        assert_eq!(processes[2].comm, "zsh");
    }

    #[test]
    fn test_multi_level_sort() {
        // 先按 CPU 降序，再按 PID 升序
        let sorter = Sorter::new(vec![
            SortKey::descending(FormatSpecifier::Pcpu),
            SortKey::ascending(FormatSpecifier::Pid),
        ]);

        let mut processes = vec![
            create_test_process(3, 50.0, 0, "c"),
            create_test_process(1, 50.0, 0, "a"),
            create_test_process(2, 30.0, 0, "b"),
            create_test_process(4, 50.0, 0, "d"),
        ];

        sorter.sort(&mut processes);

        // CPU 50% 的进程按 PID 升序排列
        assert_eq!(processes[0].pid, 1); // 50%, pid=1
        assert_eq!(processes[1].pid, 3); // 50%, pid=3
        assert_eq!(processes[2].pid, 4); // 50%, pid=4
        assert_eq!(processes[3].pid, 2); // 30%, pid=2
    }

    #[test]
    fn test_stable_sort() {
        // 测试稳定排序：相等元素保持原有顺序
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Pcpu)]);

        let mut processes = vec![
            create_test_process(1, 50.0, 0, "first"),
            create_test_process(2, 50.0, 0, "second"),
            create_test_process(3, 50.0, 0, "third"),
        ];

        sorter.sort(&mut processes);

        // 所有进程 CPU 相同，应保持原有顺序
        assert_eq!(processes[0].pid, 1);
        assert_eq!(processes[1].pid, 2);
        assert_eq!(processes[2].pid, 3);
    }

    #[test]
    fn test_empty_keys() {
        let sorter = Sorter::new(vec![]);
        let mut processes = vec![
            create_test_process(3, 0.0, 0, "c"),
            create_test_process(1, 0.0, 0, "a"),
            create_test_process(2, 0.0, 0, "b"),
        ];

        let original_order: Vec<i32> = processes.iter().map(|p| p.pid).collect();
        sorter.sort(&mut processes);
        let new_order: Vec<i32> = processes.iter().map(|p| p.pid).collect();

        // 没有排序键时，顺序不变
        assert_eq!(original_order, new_order);
    }

    #[test]
    fn test_has_keys() {
        let empty_sorter = Sorter::new(vec![]);
        assert!(!empty_sorter.has_keys());

        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Pid)]);
        assert!(sorter.has_keys());
    }

    #[test]
    fn test_sort_by_state() {
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Stat)]);
        let mut processes = vec![
            ProcessInfo {
                pid: 1,
                state: ProcessState::Sleeping,
                ..Default::default()
            },
            ProcessInfo {
                pid: 2,
                state: ProcessState::Running,
                ..Default::default()
            },
            ProcessInfo {
                pid: 3,
                state: ProcessState::Zombie,
                ..Default::default()
            },
        ];

        sorter.sort(&mut processes);

        // 按状态枚举值排序
        assert_eq!(processes[0].state, ProcessState::Running);
        assert_eq!(processes[1].state, ProcessState::Sleeping);
        assert_eq!(processes[2].state, ProcessState::Zombie);
    }

    #[test]
    fn test_sort_by_nice() {
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::Nice)]);
        let mut processes = vec![
            ProcessInfo {
                pid: 1,
                nice: 10,
                ..Default::default()
            },
            ProcessInfo {
                pid: 2,
                nice: -5,
                ..Default::default()
            },
            ProcessInfo {
                pid: 3,
                nice: 0,
                ..Default::default()
            },
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].nice, -5);
        assert_eq!(processes[1].nice, 0);
        assert_eq!(processes[2].nice, 10);
    }

    #[test]
    fn test_sort_by_user() {
        let sorter = Sorter::new(vec![SortKey::ascending(FormatSpecifier::User)]);
        let mut processes = vec![
            ProcessInfo {
                pid: 1,
                user: "root".to_string(),
                ..Default::default()
            },
            ProcessInfo {
                pid: 2,
                user: "alice".to_string(),
                ..Default::default()
            },
            ProcessInfo {
                pid: 3,
                user: "bob".to_string(),
                ..Default::default()
            },
        ];

        sorter.sort(&mut processes);

        assert_eq!(processes[0].user, "alice");
        assert_eq!(processes[1].user, "bob");
        assert_eq!(processes[2].user, "root");
    }
}
