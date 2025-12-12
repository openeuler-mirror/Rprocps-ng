//! 进程数据采集
//!
//! 定义进程采集器，用于从系统获取进程信息。

/// 进程采集器
pub struct ProcessCollector;

impl ProcessCollector {
    /// 创建新的进程采集器
    pub fn new() -> Self {
        Self
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}
