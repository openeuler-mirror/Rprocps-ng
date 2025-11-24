//! Process - 进程句柄

use super::item::Item;
use super::process_data::ProcessData;
use super::Result;
use std::sync::Arc;

/// 进程句柄
///
/// 轻量级的进程访问接口，使用类型安全的方式访问进程信息。
/// 内部使用 Arc 共享 ProcessData，克隆成本很低。
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::v2::{ProcInfo, items::*};
///
/// let info = ProcInfo::new();
/// let process = info.process(1234)?;
///
/// // 类型安全的字段访问
/// let pid: i32 = process.get::<Pid>()?;
/// let comm: String = process.get::<Comm>()?;
/// let ppid: i32 = process.get::<Ppid>()?;
/// ```
#[derive(Clone)]
pub struct Process {
    /// 共享的进程数据
    data: Arc<ProcessData>,
}

impl Process {
    /// 创建新的进程句柄
    ///
    /// 通常不直接调用，而是通过 ProcInfo::process() 获取。
    pub(crate) fn new(data: Arc<ProcessData>) -> Self {
        Self { data }
    }
    
    /// 获取进程 ID
    ///
    /// 这是唯一总是可用的字段，不会失败。
    pub fn pid(&self) -> i32 {
        self.data.pid
    }
    
    /// 类型安全地获取进程字段
    ///
    /// 使用零大小类型（ZST）作为字段标识符，
    /// 编译器会在编译时确定返回类型。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let pid: i32 = process.get::<Pid>()?;
    /// let comm: String = process.get::<Comm>()?;
    /// ```
    pub fn get<I: Item>(&self) -> Result<I::Value> {
        I::extract(&self.data)
    }
    
    /// 尝试获取字段，失败时返回 None
    ///
    /// 这是 get() 的便捷版本，将错误转换为 None。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(comm) = process.try_get::<Comm>() {
    ///     println!("Command: {}", comm);
    /// }
    /// ```
    pub fn try_get<I: Item>(&self) -> Option<I::Value> {
        self.get::<I>().ok()
    }
    
    /// 获取多个字段
    ///
    /// 这是一个宏辅助方法，允许一次获取多个字段。
    /// 实际使用时通过 `get_many!` 宏调用。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let (pid, ppid, comm) = get_many!(process, Pid, Ppid, Comm)?;
    /// ```
    pub fn get_many<T>(&self, f: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        f(self)
    }
}

impl std::fmt::Debug for Process {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Process")
            .field("pid", &self.pid())
            .finish()
    }
}

impl std::fmt::Display for Process {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Process({})", self.pid())
    }
}

impl PartialEq for Process {
    fn eq(&self, other: &Self) -> bool {
        self.pid() == other.pid()
    }
}

impl Eq for Process {}

impl std::hash::Hash for Process {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.pid().hash(state);
    }
}

/// 用于一次获取多个字段的宏
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::v2::{ProcInfo, items::*, get_many};
///
/// let info = ProcInfo::new();
/// let process = info.process(1234)?;
///
/// // 获取多个字段
/// let (pid, ppid, comm) = get_many!(process, Pid, Ppid, Comm)?;
/// println!("PID: {}, PPID: {}, Command: {}", pid, ppid, comm);
/// ```
#[macro_export]
macro_rules! get_many {
    ($process:expr, $($item:ty),+ $(,)?) => {
        $process.get_many(|p| {
            Ok((
                $(p.get::<$item>()?,)+
            ))
        })
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::process_data::ProcessData;
    
    #[test]
    fn test_process_creation() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);
        
        assert_eq!(process.pid(), 1234);
    }
    
    #[test]
    fn test_process_clone() {
        let data = Arc::new(ProcessData::new(1234));
        let process1 = Process::new(data);
        let process2 = process1.clone();
        
        assert_eq!(process1.pid(), process2.pid());
        
        // 应该共享同一个 Arc
        assert_eq!(Arc::strong_count(&process1.data), 2);
    }
    
    #[test]
    fn test_process_equality() {
        let data1 = Arc::new(ProcessData::new(1234));
        let data2 = Arc::new(ProcessData::new(1234));
        let data3 = Arc::new(ProcessData::new(5678));
        
        let process1 = Process::new(data1);
        let process2 = Process::new(data2);
        let process3 = Process::new(data3);
        
        assert_eq!(process1, process2);
        assert_ne!(process1, process3);
    }
    
    #[test]
    fn test_process_hash() {
        use std::collections::HashSet;
        
        let data1 = Arc::new(ProcessData::new(1234));
        let data2 = Arc::new(ProcessData::new(1234));
        let data3 = Arc::new(ProcessData::new(5678));
        
        let process1 = Process::new(data1);
        let process2 = Process::new(data2);
        let process3 = Process::new(data3);
        
        let mut set = HashSet::new();
        set.insert(process1);
        set.insert(process2); // 应该被认为是重复的
        set.insert(process3);
        
        assert_eq!(set.len(), 2);
    }
    
    #[test]
    fn test_process_debug() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);
        
        let debug_str = format!("{:?}", process);
        assert!(debug_str.contains("1234"));
    }
    
    #[test]
    fn test_process_display() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);
        
        let display_str = format!("{}", process);
        assert_eq!(display_str, "Process(1234)");
    }
}