//! 进程采集模块
//!
//! 负责从系统采集进程信息，使用 libproc 的 ProcInfo API。
//!
//! # 概述
//!
//! 本模块提供 [`ProcessCollector`] 结构体，用于采集系统中的进程信息。
//! 支持过滤内核工作线程和线程（轻量级进程）。
//!
//! # 示例
//!
//! ```rust,no_run
//! use pidof::collector::ProcessCollector;
//! use pidof::config::Config;
//! use libproc::ProcInfo;
//!
//! let info = ProcInfo::new();
//! let collector = ProcessCollector::new();
//! let config = Config::default();
//!
//! // 采集所有进程
//! let processes = collector.collect(&info, &config).unwrap();
//! for process in processes {
//!     println!("PID: {}", process.pid());
//! }
//! ```

use libproc::{items::*, ProcInfo, Process};

use crate::config::Config;
use crate::error::Result;

/// 进程采集器
///
/// 负责从系统采集进程信息，支持根据配置过滤进程。
///
/// # 过滤规则
///
/// - 默认排除内核工作线程（除非启用 `with_workers`）
/// - 默认排除线程（除非启用 `lightweight`）
///
/// # 示例
///
/// ```rust,no_run
/// use pidof::collector::ProcessCollector;
/// use pidof::config::Config;
/// use libproc::ProcInfo;
///
/// let info = ProcInfo::new();
/// let collector = ProcessCollector::new();
/// let config = Config::default();
///
/// let processes = collector.collect(&info, &config).unwrap();
/// println!("Found {} processes", processes.len());
/// ```
#[derive(Debug, Default)]
pub struct ProcessCollector;

impl ProcessCollector {
    /// 创建新的进程采集器
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::collector::ProcessCollector;
    ///
    /// let collector = ProcessCollector::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 采集所有进程
    ///
    /// 根据配置过滤内核工作线程和线程。
    ///
    /// # 参数
    ///
    /// - `info`: libproc 的 ProcInfo 实例
    /// - `config`: 运行时配置
    ///
    /// # 返回值
    ///
    /// 返回符合条件的进程列表。
    ///
    /// # 错误
    ///
    /// 当无法访问 /proc 文件系统时返回错误。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use pidof::collector::ProcessCollector;
    /// use pidof::config::Config;
    /// use libproc::ProcInfo;
    ///
    /// let info = ProcInfo::new();
    /// let collector = ProcessCollector::new();
    /// let mut config = Config::default();
    ///
    /// // 默认不包含工作线程和线程
    /// let processes = collector.collect(&info, &config).unwrap();
    ///
    /// // 包含工作线程
    /// config.with_workers = true;
    /// let processes_with_workers = collector.collect(&info, &config).unwrap();
    ///
    /// // 包含线程
    /// config.lightweight = true;
    /// let processes_with_threads = collector.collect(&info, &config).unwrap();
    /// ```
    pub fn collect(&self, info: &ProcInfo, config: &Config) -> Result<Vec<Process>> {
        let processes = info.processes()?;
        let mut result = Vec::new();

        for process in processes {
            // 过滤内核工作线程（除非启用 with_workers）
            if !config.with_workers && self.is_kernel_worker(&process) {
                continue;
            }

            // 过滤线程（除非启用 lightweight）
            if !config.lightweight && self.is_thread(&process) {
                continue;
            }

            result.push(process);
        }

        Ok(result)
    }

    /// 判断进程是否为内核工作线程
    ///
    /// 内核工作线程的特征：
    /// - 没有可执行文件路径（`/proc/\[pid\]/exe` 不存在或无法读取）
    /// - 命令名通常以方括号包围，如 `[kworker/0:0]`
    ///
    /// # 参数
    ///
    /// - `process`: 要检查的进程
    ///
    /// # 返回值
    ///
    /// 如果是内核工作线程返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use pidof::collector::ProcessCollector;
    /// use libproc::ProcInfo;
    ///
    /// let info = ProcInfo::new();
    /// let collector = ProcessCollector::new();
    ///
    /// // 检查 PID 1（通常不是内核工作线程）
    /// let process = info.process(1).unwrap();
    /// assert!(!collector.is_kernel_worker(&process));
    /// ```
    pub fn is_kernel_worker(&self, process: &Process) -> bool {
        // 内核线程没有可执行文件路径
        if process.try_get::<Exe>().is_some() {
            return false;
        }

        // 检查命令名是否以方括号包围（内核线程的特征）
        if let Some(comm) = process.try_get::<Comm>() {
            // 内核线程的命令名通常以方括号包围
            // 例如：[kworker/0:0], [migration/0], [ksoftirqd/0]
            if comm.starts_with('[') && comm.ends_with(']') {
                return true;
            }
        }

        // 如果没有 exe 且 cmdline 为空，也认为是内核线程
        if let Some(cmdline) = process.try_get::<Cmdline>() {
            if cmdline.is_empty() {
                return true;
            }
        } else {
            // 无法读取 cmdline，可能是内核线程
            return true;
        }

        false
    }

    /// 判断进程是否为线程（轻量级进程）
    ///
    /// 线程的特征是 PID 不等于主线程 ID（TGID）。
    /// 在 Linux 中，线程组中的每个线程都有自己的 PID，
    /// 但它们共享同一个 TGID（等于主线程的 PID）。
    ///
    /// # 参数
    ///
    /// - `process`: 要检查的进程
    ///
    /// # 返回值
    ///
    /// 如果是线程（非主线程）返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use pidof::collector::ProcessCollector;
    /// use libproc::ProcInfo;
    ///
    /// let info = ProcInfo::new();
    /// let collector = ProcessCollector::new();
    ///
    /// // 检查 PID 1（通常是主进程，不是线程）
    /// let process = info.process(1).unwrap();
    /// assert!(!collector.is_thread(&process));
    /// ```
    pub fn is_thread(&self, process: &Process) -> bool {
        // 获取进程的 PID
        let pid = process.pid();

        // 获取主线程 ID（TGID）
        // 在 libproc 中，MainThreadId 返回的是进程的 PID（即 TGID）
        // 对于线程，我们需要检查 /proc/[pid]/status 中的 Tgid 字段
        if let Some(tgid) = self.get_tgid(process) {
            // 如果 PID != TGID，则是线程
            return pid != tgid;
        }

        // 如果无法获取 TGID，假设不是线程
        false
    }

    /// 获取进程的 TGID（线程组 ID）
    ///
    /// 从 /proc/[pid]/status 文件中读取 Tgid 字段。
    ///
    /// # 参数
    ///
    /// - `process`: 要检查的进程
    ///
    /// # 返回值
    ///
    /// 返回 TGID，如果无法读取则返回 None。
    fn get_tgid(&self, process: &Process) -> Option<i32> {
        // 读取 /proc/[pid]/status 文件获取 Tgid
        let status_path = format!("/proc/{}/status", process.pid());
        let content = std::fs::read_to_string(&status_path).ok()?;

        for line in content.lines() {
            if line.starts_with("Tgid:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return parts[1].parse().ok();
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== ProcessCollector 创建测试 ====================

    #[test]
    fn test_collector_new() {
        let collector = ProcessCollector::new();
        // 确保可以创建
        let _ = format!("{:?}", collector);
    }

    #[test]
    fn test_collector_default() {
        let collector = ProcessCollector::default();
        let _ = format!("{:?}", collector);
    }

    // ==================== collect() 测试 ====================

    #[test]
    fn test_collect_basic() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();
        let config = Config::default();

        let processes = collector.collect(&info, &config).unwrap();

        // 应该至少有一些进程
        assert!(!processes.is_empty());

        // PID 1 应该在列表中（init/systemd）
        let has_pid_1 = processes.iter().any(|p| p.pid() == 1);
        assert!(has_pid_1, "PID 1 should be in the process list");
    }

    #[test]
    fn test_collect_with_workers() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 不包含工作线程
        let config_without_workers = Config {
            with_workers: false,
            ..Config::default()
        };
        let processes_without = collector.collect(&info, &config_without_workers).unwrap();

        // 包含工作线程
        let config_with_workers = Config {
            with_workers: true,
            ..Config::default()
        };
        let processes_with = collector.collect(&info, &config_with_workers).unwrap();

        // 包含工作线程时应该有更多或相同数量的进程
        assert!(
            processes_with.len() >= processes_without.len(),
            "With workers should have >= processes: {} vs {}",
            processes_with.len(),
            processes_without.len()
        );
    }

    #[test]
    fn test_collect_with_lightweight() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 不包含线程
        let config_without_threads = Config {
            lightweight: false,
            ..Config::default()
        };
        let processes_without = collector.collect(&info, &config_without_threads).unwrap();

        // 包含线程
        let config_with_threads = Config {
            lightweight: true,
            ..Config::default()
        };
        let processes_with = collector.collect(&info, &config_with_threads).unwrap();

        // 包含线程时应该有更多或相同数量的进程
        assert!(
            processes_with.len() >= processes_without.len(),
            "With threads should have >= processes: {} vs {}",
            processes_with.len(),
            processes_without.len()
        );
    }

    // ==================== is_kernel_worker() 测试 ====================

    #[test]
    fn test_is_kernel_worker_pid_1() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // PID 1 (init/systemd) 不应该是内核工作线程
        let process = info.process(1).unwrap();
        assert!(
            !collector.is_kernel_worker(&process),
            "PID 1 should not be a kernel worker"
        );
    }

    #[test]
    fn test_is_kernel_worker_detection() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 遍历所有进程，检查内核工作线程的检测
        let processes = info.processes().unwrap();
        let mut found_worker = false;
        let mut found_non_worker = false;

        for process in processes {
            let is_worker = collector.is_kernel_worker(&process);
            if is_worker {
                found_worker = true;
                // 内核工作线程应该没有 exe
                assert!(
                    process.try_get::<Exe>().is_none(),
                    "Kernel worker should not have exe"
                );
            } else {
                found_non_worker = true;
            }

            if found_worker && found_non_worker {
                break;
            }
        }

        // 应该至少找到一个非工作线程（如 init）
        assert!(
            found_non_worker,
            "Should find at least one non-worker process"
        );
    }

    // ==================== is_thread() 测试 ====================

    #[test]
    fn test_is_thread_pid_1() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // PID 1 不应该是线程
        let process = info.process(1).unwrap();
        assert!(
            !collector.is_thread(&process),
            "PID 1 should not be a thread"
        );
    }

    #[test]
    fn test_is_thread_main_process() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 当前进程不应该是线程
        let current_pid = std::process::id() as i32;
        if let Ok(process) = info.process(current_pid) {
            assert!(
                !collector.is_thread(&process),
                "Current process should not be a thread"
            );
        }
    }

    // ==================== get_tgid() 测试 ====================

    #[test]
    fn test_get_tgid_pid_1() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        let process = info.process(1).unwrap();
        let tgid = collector.get_tgid(&process);

        // PID 1 的 TGID 应该是 1
        assert_eq!(tgid, Some(1), "TGID of PID 1 should be 1");
    }

    #[test]
    fn test_get_tgid_current_process() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        let current_pid = std::process::id() as i32;
        if let Ok(process) = info.process(current_pid) {
            let tgid = collector.get_tgid(&process);
            // 当前进程的 TGID 应该等于其 PID
            assert_eq!(
                tgid,
                Some(current_pid),
                "TGID of current process should equal its PID"
            );
        }
    }

    // ==================== 集成测试 ====================

    #[test]
    fn test_collect_filters_workers_correctly() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 不包含工作线程
        let config = Config {
            with_workers: false,
            ..Config::default()
        };
        let processes = collector.collect(&info, &config).unwrap();

        // 验证结果中没有内核工作线程
        for process in &processes {
            assert!(
                !collector.is_kernel_worker(process),
                "Collected processes should not include kernel workers when with_workers=false"
            );
        }
    }

    #[test]
    fn test_collect_filters_threads_correctly() {
        let info = ProcInfo::new();
        let collector = ProcessCollector::new();

        // 不包含线程
        let config = Config {
            lightweight: false,
            ..Config::default()
        };
        let processes = collector.collect(&info, &config).unwrap();

        // 验证结果中没有线程
        for process in &processes {
            assert!(
                !collector.is_thread(process),
                "Collected processes should not include threads when lightweight=false"
            );
        }
    }
}
