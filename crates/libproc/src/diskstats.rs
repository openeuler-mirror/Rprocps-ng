//! 磁盘统计信息读取功能
//!
//! 提供从 /proc/diskstats 读取磁盘统计信息的接口。

use crate::{Error, Result};
use std::fs;

/// 磁盘统计数据
///
/// 包含从 /proc/diskstats 读取的单个设备的统计信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskStats {
    /// 主设备号
    pub major: u32,
    /// 次设备号
    pub minor: u32,
    /// 设备名称
    pub device: String,
    /// 完成的读操作数
    pub reads: u64,
    /// 合并的读操作数
    pub reads_merged: u64,
    /// 读取的扇区数
    pub sectors_read: u64,
    /// 读操作花费的时间（毫秒）
    pub read_time: u64,
    /// 完成的写操作数
    pub writes: u64,
    /// 合并的写操作数
    pub writes_merged: u64,
    /// 写入的扇区数
    pub sectors_written: u64,
    /// 写操作花费的时间（毫秒）
    pub write_time: u64,
    /// 正在进行的 I/O 操作数
    pub io_in_progress: u64,
    /// I/O 操作花费的时间（毫秒）
    pub io_time: u64,
    /// 加权的 I/O 时间（毫秒）
    pub io_time_weighted: u64,
}

impl DiskStats {
    /// 判断设备是否为物理磁盘（而非分区）
    ///
    /// 物理磁盘的设备名通常不包含数字后缀，例如：
    /// - sda, sdb, nvme0n1 是物理磁盘
    /// - sda1, sdb2, nvme0n1p1 是分区
    ///
    /// # 返回
    ///
    /// 如果是物理磁盘返回 true，否则返回 false。
    pub fn is_disk(&self) -> bool {
        is_disk_device(&self.device)
    }
}

/// 判断设备名是否为物理磁盘
///
/// # 参数
///
/// * `device` - 设备名称
///
/// # 返回
///
/// 如果是物理磁盘返回 true，否则返回 false。
fn is_disk_device(device: &str) -> bool {
    // 跳过 loop, ram, dm- 等虚拟设备
    if device.starts_with("loop")
        || device.starts_with("ram")
        || device.starts_with("dm-")
        || device.starts_with("sr")
    {
        return false;
    }

    // NVMe 设备：nvme0n1 是磁盘，nvme0n1p1 是分区
    if device.starts_with("nvme") {
        return !device.contains('p') || device.ends_with(|c: char| !c.is_ascii_digit());
    }

    // MMC 设备：mmcblk0 是磁盘，mmcblk0p1 是分区
    if device.starts_with("mmcblk") {
        return !device.contains('p') || device.ends_with(|c: char| !c.is_ascii_digit());
    }

    // 传统设备：sda, hda, vda 等是磁盘，sda1, hda1, vda1 等是分区
    // 磁盘名称不以数字结尾
    !device.chars().last().map_or(false, |c| c.is_ascii_digit())
}

/// 读取所有磁盘统计信息
///
/// 从 /proc/diskstats 文件读取所有设备的统计数据。
///
/// # 返回
///
/// 成功时返回包含所有设备统计信息的 Vec。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_diskstats;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let disks = read_diskstats()?;
/// for disk in disks {
///     println!("{}: {} reads, {} writes", disk.device, disk.reads, disk.writes);
/// }
/// # Ok(())
/// # }
/// ```
pub fn read_diskstats() -> Result<Vec<DiskStats>> {
    read_diskstats_from("/proc/diskstats")
}

/// 读取指定设备的磁盘统计信息
///
/// 从 /proc/diskstats 文件读取指定设备的统计数据。
///
/// # 参数
///
/// * `device` - 设备名称（例如 "sda", "nvme0n1"）
///
/// # 返回
///
/// 成功时返回指定设备的统计信息。
///
/// # 错误
///
/// 当文件不存在、无法读取、设备不存在或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_diskstats_for_device;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let disk = read_diskstats_for_device("sda")?;
/// println!("{}: {} reads, {} writes", disk.device, disk.reads, disk.writes);
/// # Ok(())
/// # }
/// ```
pub fn read_diskstats_for_device(device: &str) -> Result<DiskStats> {
    let all_disks = read_diskstats()?;
    all_disks
        .into_iter()
        .find(|d| d.device == device)
        .ok_or_else(|| Error::ParseError {
            field: "device".to_string(),
            message: format!("设备 '{}' 不存在", device),
        })
}

/// 读取所有物理磁盘的统计信息（过滤掉分区）
///
/// 从 /proc/diskstats 文件读取所有物理磁盘的统计数据，自动过滤掉分区。
///
/// # 返回
///
/// 成功时返回包含所有物理磁盘统计信息的 Vec。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_disk_only_stats;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let disks = read_disk_only_stats()?;
/// for disk in disks {
///     println!("磁盘 {}: {} reads, {} writes", disk.device, disk.reads, disk.writes);
/// }
/// # Ok(())
/// # }
/// ```
pub fn read_disk_only_stats() -> Result<Vec<DiskStats>> {
    let all_disks = read_diskstats()?;
    Ok(all_disks.into_iter().filter(|d| d.is_disk()).collect())
}

/// 从指定路径读取磁盘统计信息（用于测试）
fn read_diskstats_from(path: &str) -> Result<Vec<DiskStats>> {
    let content = fs::read_to_string(path)?;
    parse_diskstats(&content)
}

/// 解析 /proc/diskstats 文件内容
fn parse_diskstats(content: &str) -> Result<Vec<DiskStats>> {
    let mut disks = Vec::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match parse_diskstats_line(line) {
            Ok(disk) => disks.push(disk),
            Err(e) => {
                // 跳过无法解析的行，但记录错误
                eprintln!("警告: 跳过无法解析的行: {}", e);
                continue;
            }
        }
    }

    Ok(disks)
}

/// 解析单行 diskstats 数据
fn parse_diskstats_line(line: &str) -> Result<DiskStats> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    if parts.len() < 14 {
        return Err(Error::ParseError {
            field: "diskstats".to_string(),
            message: format!("期望至少 14 个字段，实际 {}", parts.len()),
        });
    }

    let parse_u32 = |index: usize, name: &str| -> Result<u32> {
        parts[index].parse::<u32>().map_err(|e| Error::ParseError {
            field: name.to_string(),
            message: format!("无法解析 '{}': {}", parts[index], e),
        })
    };

    let parse_u64 = |index: usize, name: &str| -> Result<u64> {
        parts[index].parse::<u64>().map_err(|e| Error::ParseError {
            field: name.to_string(),
            message: format!("无法解析 '{}': {}", parts[index], e),
        })
    };

    Ok(DiskStats {
        major: parse_u32(0, "major")?,
        minor: parse_u32(1, "minor")?,
        device: parts[2].to_string(),
        reads: parse_u64(3, "reads")?,
        reads_merged: parse_u64(4, "reads_merged")?,
        sectors_read: parse_u64(5, "sectors_read")?,
        read_time: parse_u64(6, "read_time")?,
        writes: parse_u64(7, "writes")?,
        writes_merged: parse_u64(8, "writes_merged")?,
        sectors_written: parse_u64(9, "sectors_written")?,
        write_time: parse_u64(10, "write_time")?,
        io_in_progress: parse_u64(11, "io_in_progress")?,
        io_time: parse_u64(12, "io_time")?,
        io_time_weighted: parse_u64(13, "io_time_weighted")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_diskstats_line_valid() {
        let line = "   8       0 sda 1000 100 50000 2000 3000 200 60000 4000 0 5000 6000";
        let result = parse_diskstats_line(line);
        assert!(result.is_ok());

        let disk = result.unwrap();
        assert_eq!(disk.major, 8);
        assert_eq!(disk.minor, 0);
        assert_eq!(disk.device, "sda");
        assert_eq!(disk.reads, 1000);
        assert_eq!(disk.reads_merged, 100);
        assert_eq!(disk.sectors_read, 50000);
        assert_eq!(disk.read_time, 2000);
        assert_eq!(disk.writes, 3000);
        assert_eq!(disk.writes_merged, 200);
        assert_eq!(disk.sectors_written, 60000);
        assert_eq!(disk.write_time, 4000);
        assert_eq!(disk.io_in_progress, 0);
        assert_eq!(disk.io_time, 5000);
        assert_eq!(disk.io_time_weighted, 6000);
    }

    #[test]
    fn test_parse_diskstats_line_insufficient_fields() {
        let line = "8 0 sda 1000 100";
        let result = parse_diskstats_line(line);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_diskstats_line_invalid_number() {
        let line = "8 0 sda abc 100 50000 2000 3000 200 60000 4000 0 5000 6000";
        let result = parse_diskstats_line(line);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_diskstats_valid() {
        let content = "   8       0 sda 1000 100 50000 2000 3000 200 60000 4000 0 5000 6000\n\
                       8       1 sda1 500 50 25000 1000 1500 100 30000 2000 0 2500 3000\n";
        let result = parse_diskstats(content);
        assert!(result.is_ok());

        let disks = result.unwrap();
        assert_eq!(disks.len(), 2);
        assert_eq!(disks[0].device, "sda");
        assert_eq!(disks[1].device, "sda1");
    }

    #[test]
    fn test_parse_diskstats_empty() {
        let content = "";
        let result = parse_diskstats(content);
        assert!(result.is_ok());
        let disks = result.unwrap();
        assert!(disks.is_empty());
    }

    #[test]
    fn test_is_disk_device_traditional() {
        assert!(is_disk_device("sda"));
        assert!(is_disk_device("sdb"));
        assert!(is_disk_device("hda"));
        assert!(is_disk_device("vda"));
        assert!(!is_disk_device("sda1"));
        assert!(!is_disk_device("sdb2"));
        assert!(!is_disk_device("hda3"));
        assert!(!is_disk_device("vda1"));
    }

    #[test]
    fn test_is_disk_device_nvme() {
        assert!(is_disk_device("nvme0n1"));
        assert!(is_disk_device("nvme1n1"));
        assert!(!is_disk_device("nvme0n1p1"));
        assert!(!is_disk_device("nvme0n1p2"));
    }

    #[test]
    fn test_is_disk_device_mmc() {
        assert!(is_disk_device("mmcblk0"));
        assert!(is_disk_device("mmcblk1"));
        assert!(!is_disk_device("mmcblk0p1"));
        assert!(!is_disk_device("mmcblk0p2"));
    }

    #[test]
    fn test_is_disk_device_virtual() {
        assert!(!is_disk_device("loop0"));
        assert!(!is_disk_device("loop1"));
        assert!(!is_disk_device("ram0"));
        assert!(!is_disk_device("dm-0"));
        assert!(!is_disk_device("sr0"));
    }

    #[test]
    fn test_disk_stats_is_disk() {
        let disk = DiskStats {
            major: 8,
            minor: 0,
            device: "sda".to_string(),
            reads: 0,
            reads_merged: 0,
            sectors_read: 0,
            read_time: 0,
            writes: 0,
            writes_merged: 0,
            sectors_written: 0,
            write_time: 0,
            io_in_progress: 0,
            io_time: 0,
            io_time_weighted: 0,
        };
        assert!(disk.is_disk());

        let partition = DiskStats {
            device: "sda1".to_string(),
            ..disk
        };
        assert!(!partition.is_disk());
    }

    #[test]
    fn test_disk_stats_clone() {
        let disk = DiskStats {
            major: 8,
            minor: 0,
            device: "sda".to_string(),
            reads: 1000,
            reads_merged: 100,
            sectors_read: 50000,
            read_time: 2000,
            writes: 3000,
            writes_merged: 200,
            sectors_written: 60000,
            write_time: 4000,
            io_in_progress: 0,
            io_time: 5000,
            io_time_weighted: 6000,
        };
        let cloned = disk.clone();
        assert_eq!(disk, cloned);
    }

    #[test]
    fn test_read_diskstats_real() {
        let result = read_diskstats();
        assert!(result.is_ok());

        let disks = result.unwrap();
        // 系统应该至少有一些设备
        assert!(!disks.is_empty());
    }

    #[test]
    fn test_read_disk_only_stats_real() {
        let result = read_disk_only_stats();
        assert!(result.is_ok());

        let disks = result.unwrap();
        // 验证所有返回的设备都是磁盘而非分区
        for disk in disks {
            assert!(disk.is_disk());
        }
    }
}
