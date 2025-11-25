//! 网络信息相关的 Item 实现
//!
//! 这些 Item 从 /proc/[pid]/net/ 目录中读取进程的网络统计信息。

use crate::v2::{Item, ItemId, Result};
use crate::v2::process_data::ProcessData;

/// TCP 连接数
///
/// 统计进程打开的TCP连接数量。
pub struct TcpConnections;

impl Item for TcpConnections {
    const ID: ItemId = ItemId::TcpConnections;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.net()?.tcp_connections)
    }
}

/// TCP6 连接数
///
/// 统计进程打开的TCP6(IPv6)连接数量。
pub struct Tcp6Connections;

impl Item for Tcp6Connections {
    const ID: ItemId = ItemId::Tcp6Connections;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.net()?.tcp6_connections)
    }
}

/// UDP 套接字数
///
/// 统计进程打开的UDP套接字数量。
pub struct UdpSockets;

impl Item for UdpSockets {
    const ID: ItemId = ItemId::UdpSockets;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.net()?.udp_sockets)
    }
}

/// UDP6 套接字数
///
/// 统计进程打开的UDP6(IPv6)套接字数量。
pub struct Udp6Sockets;

impl Item for Udp6Sockets {
    const ID: ItemId = ItemId::Udp6Sockets;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.net()?.udp6_sockets)
    }
}

/// Unix 域套接字数
///
/// 统计进程打开的Unix域套接字数量。
pub struct UnixSockets;

impl Item for UnixSockets {
    const ID: ItemId = ItemId::UnixSockets;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.net()?.unix_sockets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_net_item_ids() {
        assert_eq!(TcpConnections::ID, ItemId::TcpConnections);
        assert_eq!(Tcp6Connections::ID, ItemId::Tcp6Connections);
        assert_eq!(UdpSockets::ID, ItemId::UdpSockets);
        assert_eq!(Udp6Sockets::ID, ItemId::Udp6Sockets);
        assert_eq!(UnixSockets::ID, ItemId::UnixSockets);
    }
    
    #[test]
    fn test_net_items_are_zst() {
        use std::mem::size_of;
        
        assert_eq!(size_of::<TcpConnections>(), 0);
        assert_eq!(size_of::<Tcp6Connections>(), 0);
        assert_eq!(size_of::<UdpSockets>(), 0);
        assert_eq!(size_of::<Udp6Sockets>(), 0);
        assert_eq!(size_of::<UnixSockets>(), 0);
    }
}