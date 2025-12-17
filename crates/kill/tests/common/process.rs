//! 测试进程管理器
//!
//! 提供用于测试的进程创建和管理功能

use std::process::{Child, Command};
use std::time::Duration;

/// 测试进程管理器
#[allow(dead_code)]
pub struct TestProcess {
    child: Child,
    pid: u32,
}

#[allow(dead_code)]
impl TestProcess {
    /// 启动一个新的测试进程
    pub fn spawn() -> Self {
        let child = Command::new("sleep")
            .arg("300")
            .spawn()
            .expect("Failed to spawn test process");

        let pid = child.id();

        // 等待进程启动
        std::thread::sleep(Duration::from_millis(100));

        // 验证进程存在
        #[cfg(target_os = "linux")]
        {
            let proc_path = format!("/proc/{}", pid);
            if !std::path::Path::new(&proc_path).exists() {
                panic!("Test process {} failed to start", pid);
            }
        }

        Self { child, pid }
    }

    /// 获取进程 ID
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// 检查进程是否仍在运行
    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_none()
    }

    /// 清理进程
    pub fn cleanup(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for TestProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 批量启动测试进程
#[allow(dead_code)]
pub struct TestProcessBatch {
    processes: Vec<TestProcess>,
}

#[allow(dead_code)]
impl TestProcessBatch {
    /// 创建指定数量的测试进程
    pub fn spawn(count: usize) -> Self {
        let processes = (0..count).map(|_| TestProcess::spawn()).collect();

        Self { processes }
    }

    /// 获取所有进程的 PID
    pub fn pids(&self) -> Vec<u32> {
        self.processes.iter().map(|p| p.pid()).collect()
    }

    /// 获取 PID 字符串列表
    pub fn pid_strings(&self) -> Vec<String> {
        self.pids().iter().map(|p| p.to_string()).collect()
    }

    /// 清理所有进程
    pub fn cleanup(self) {
        for process in self.processes {
            process.cleanup();
        }
    }
}
