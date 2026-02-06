//! Item trait - 类型安全的字段访问系统

use super::process_data::ProcessData;
use super::Result;

/// 项标识符 - 唯一标识一个可查询的字段
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum ItemId {
    // 基本信息
    Pid,
    Ppid,
    Comm,
    Cmdline,
    Environ,
    State,

    // 用户和组
    Euid,
    Ruid,
    Suid,
    Fuid,
    Egid,
    Rgid,
    Sgid,
    Fgid,

    // 时间相关
    Utime,
    Stime,
    Cutime,
    Cstime,
    Starttime,

    // 终端和会话
    Session,
    TtyNr,
    Tpgid,
    Pgrp,

    // 优先级和调度
    Priority,
    Nice,
    NumThreads,
    Processor,
    Policy,

    // 内存
    VsizeBytes,
    RssBytes,
    ShrBytes,
    VmLck,
    /// 文本驻留集大小（页）
    Trs,
    /// 数据驻留集大小（页）
    Drs,
    /// 主要页面错误数
    Majflt,

    // I/O 统计
    ReadBytes,
    WriteBytes,
    RChar,
    WChar,
    SyscR,
    SyscW,
    CancelledWriteBytes,

    // 网络信息
    TcpConnections,
    Tcp6Connections,
    UdpSockets,
    Udp6Sockets,
    UnixSockets,

    // 线程信息
    ThreadCount,
    ThreadIds,
    MainThreadId,

    // 其他
    Flags,
    Wchan,

    // 文件系统相关
    Exe,
    Root,
    Cwd,

    // 信号掩码
    SigPending,
    SigBlocked,
    SigIgnored,
    SigCaught,
}

/// Item trait - 定义如何从 ProcessData 中提取特定字段
///
/// 这是一个零大小类型（ZST）trait，用于类型级编程。
/// 每个具体的 Item 类型（如 Pid, Comm 等）都是零大小的，
/// 只在编译时存在，运行时没有开销。
///
/// # 示例
///
/// ```rust,ignore
/// // 定义一个新的 Item
/// pub struct Pid;
///
/// impl Item for Pid {
///     const ID: ItemId = ItemId::Pid;
///     type Value = i32;
///     
///     fn extract(data: &ProcessData) -> Result<i32> {
///         Ok(data.pid)
///     }
/// }
/// ```
pub trait Item: Sized {
    /// 项的唯一标识符
    const ID: ItemId;

    /// 项的值类型
    type Value;

    /// 从 ProcessData 中提取值
    ///
    /// 如果数据不可用或提取失败，返回 Error。
    fn extract(data: &ProcessData) -> Result<Self::Value>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_item_id_equality() {
        assert_eq!(ItemId::Pid, ItemId::Pid);
        assert_ne!(ItemId::Pid, ItemId::Ppid);
    }

    #[test]
    fn test_item_id_hash() {
        use std::collections::HashSet;

        let mut set = HashSet::new();
        set.insert(ItemId::Pid);
        set.insert(ItemId::Ppid);
        set.insert(ItemId::Pid); // 重复

        assert_eq!(set.len(), 2);
        assert!(set.contains(&ItemId::Pid));
        assert!(set.contains(&ItemId::Ppid));
    }
}
