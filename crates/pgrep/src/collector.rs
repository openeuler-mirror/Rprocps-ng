//! 进程数据采集
//!
//! 通过 libproc 采集进程信息，利用其类型安全的 Item 系统。
//!
//! # 需求
//!
//! - 需求 1.1: 基本匹配功能
//! - 需求 3.1: 匹配完整命令行

use libproc::{items::*, ProcInfo};

use crate::error::Result;
use crate::matcher::ProcessInfo;

/// 进程采集器
///
/// 使用 libproc 的 ProcInfo 和 Process 类型访问进程信息，
/// 利用 Item 类型系统获取各种进程属性。
///
/// # 需求
///
/// - 需求 1.1: 基本匹配功能
#[derive(Debug, Clone, Copy)]
pub struct ProcessCollector;

impl ProcessCollector {
    /// 创建新的进程采集器
    pub fn new() -> Self {
        Self
    }

    /// 采集所有进程信息
    ///
    /// 使用 libproc 遍历所有进程，通过 Item 类型获取：
    /// - Comm: 进程名
    /// - Cmdline: 完整命令行
    /// - Starttime: 启动时间
    /// - Euid/Ruid: 有效/真实用户 ID
    /// - TtyNr: 终端号
    /// - Ppid: 父进程 ID
    /// - Session: 会话 ID
    ///
    /// # 返回
    ///
    /// 成功时返回进程信息列表，失败时返回错误。
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 基本匹配功能
    /// - 需求 3.1: 匹配完整命令行
    pub fn collect_all(&self) -> Result<Vec<ProcessInfo>> {
        let proc_info = ProcInfo::new();
        let mut processes = Vec::new();

        // 获取当前进程的 PID，用于排除自身
        let self_pid = std::process::id() as i32;

        // 遍历所有进程
        if let Ok(iter) = proc_info.processes() {
            for process in iter {
                let pid = process.pid();

                // 排除自身进程
                if pid == self_pid {
                    continue;
                }

                // 尝试采集进程信息
                if let Some(info) = self.collect_process(&process) {
                    processes.push(info);
                }
            }
        }

        Ok(processes)
    }

    /// 采集单个进程信息
    ///
    /// # 参数
    ///
    /// * `process` - libproc 进程句柄
    ///
    /// # 返回
    ///
    /// 成功时返回进程信息，失败时返回 None
    fn collect_process(&self, process: &libproc::Process) -> Option<ProcessInfo> {
        let pid = process.pid();

        // 获取进程名（comm）
        let name = process.get::<Comm>().ok()?;

        // 获取命令行
        let cmdline = process
            .get::<Cmdline>()
            .ok()
            .map(|args| args.join(" "))
            .unwrap_or_default();

        // 获取启动时间
        let start_time = process.get::<Starttime>().unwrap_or(0);

        // 获取有效用户 ID
        let euid = process.get::<Euid>().unwrap_or(0);

        // 获取真实用户 ID
        let uid = process.get::<Ruid>().unwrap_or(0);

        // 获取进程组 ID
        let pgrp = process.get::<Session>().unwrap_or(0);

        // 获取终端
        let tty = Self::get_tty_name(process.get::<TtyNr>().unwrap_or(0));

        // 获取父进程 ID
        let ppid = process.get::<Ppid>().unwrap_or(0);

        // 获取会话 ID
        let sid = process.get::<Session>().unwrap_or(0);

        Some(ProcessInfo {
            pid,
            name,
            cmdline,
            start_time,
            euid,
            uid,
            pgrp,
            tty,
            ppid,
            sid,
        })
    }

    /// 将终端号转换为终端名称
    ///
    /// # 参数
    ///
    /// * `tty_nr` - 终端号
    ///
    /// # 返回
    ///
    /// 终端名称字符串
    fn get_tty_name(tty_nr: i32) -> String {
        if tty_nr == 0 {
            return "?".to_string();
        }

        // 解析主设备号和次设备号
        let major = (tty_nr >> 8) & 0xff;
        let minor = tty_nr & 0xff;

        // 根据主设备号确定终端类型
        match major {
            4 => {
                // tty 设备
                if minor < 64 {
                    format!("tty{}", minor)
                } else {
                    format!("ttyS{}", minor - 64)
                }
            }
            136..=143 => {
                // pts 设备
                let pts_num = ((major - 136) << 8) | minor;
                format!("pts/{}", pts_num)
            }
            _ => "?".to_string(),
        }
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    // ==================== ProcessCollector 结构测试 ====================

    #[test]
    fn test_collector_new() {
        let _collector = ProcessCollector::new();
        // ProcessCollector 是零大小类型，无需断言
    }

    #[test]
    fn test_collector_default() {
        let _collector = ProcessCollector::default();
        // ProcessCollector 是零大小类型，无需断言
    }

    // ==================== collect_all 测试 ====================

    #[test]
    fn test_collect_all_returns_processes() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 应该至少有一些进程
        assert!(!processes.is_empty());
    }

    #[test]
    fn test_collect_all_contains_init() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 应该包含 PID 1 (init/systemd)
        let init = processes.iter().find(|p| p.pid == 1);
        assert!(init.is_some());

        let init = init.unwrap();
        assert!(!init.name.is_empty());
    }

    #[test]
    fn test_collect_all_excludes_self() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        let self_pid = std::process::id() as i32;
        let self_process = processes.iter().find(|p| p.pid == self_pid);
        assert!(self_process.is_none());
    }

    #[test]
    fn test_collected_process_has_valid_fields() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 检查第一个进程的字段
        if let Some(process) = processes.first() {
            assert!(process.pid > 0);
            assert!(!process.name.is_empty());
            // ppid 可以是 0（对于 init）
            assert!(process.ppid >= 0);
        }
    }

    // ==================== get_tty_name 测试 ====================

    #[test]
    fn test_tty_name_zero() {
        assert_eq!(ProcessCollector::get_tty_name(0), "?");
    }

    #[test]
    fn test_tty_name_tty() {
        // tty1 = major 4, minor 1 = (4 << 8) | 1 = 1025
        assert_eq!(ProcessCollector::get_tty_name(1025), "tty1");
    }

    #[test]
    fn test_tty_name_pts() {
        // pts/0 = major 136, minor 0 = (136 << 8) | 0 = 34816
        assert_eq!(ProcessCollector::get_tty_name(34816), "pts/0");
        // pts/1 = major 136, minor 1 = (136 << 8) | 1 = 34817
        assert_eq!(ProcessCollector::get_tty_name(34817), "pts/1");
    }

    #[test]
    fn test_tty_name_unknown() {
        // 未知的主设备号
        assert_eq!(ProcessCollector::get_tty_name(256), "?"); // major 1, minor 0
    }

    // ==================== ProcessInfo 字段测试 ====================

    #[test]
    fn test_process_info_cmdline() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // 找一个有命令行的进程
        let with_cmdline = processes.iter().find(|p| !p.cmdline.is_empty());
        // 大多数进程应该有命令行
        assert!(with_cmdline.is_some());
    }

    #[test]
    fn test_process_info_start_time() {
        let collector = ProcessCollector::new();
        let processes = collector.collect_all().unwrap();

        // init 进程的启动时间应该是最早的
        if let Some(init) = processes.iter().find(|p| p.pid == 1) {
            // 启动时间应该是一个有效值
            assert!(init.start_time < u64::MAX);
        }
    }
}
