//! PID 文件处理
//!
//! 实现 PID 文件读取和锁定检查功能。
//!
//! # 需求
//!
//! - 需求 5.1: 从 PID 文件读取进程 ID
//! - 需求 5.2: 检查 PID 文件是否被锁定

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::io::AsRawFd;
use std::path::Path;

use crate::error::{PgrepError, Result};

/// 从 PID 文件读取 PID
///
/// # 参数
///
/// * `path` - PID 文件路径
///
/// # 返回
///
/// 成功时返回 PID，失败时返回错误
///
/// # 需求
///
/// - 需求 5.1: 从 PID 文件读取进程 ID
pub fn read_pidfile<P: AsRef<Path>>(path: P) -> Result<i32> {
    let file = File::open(path.as_ref())?;
    let reader = BufReader::new(file);

    // 读取第一行
    if let Some(line) = reader.lines().next() {
        let line = line?;
        let trimmed = line.trim();

        // 解析 PID
        trimmed
            .parse::<i32>()
            .map_err(|_| PgrepError::InvalidPidfile(format!("invalid PID: {}", trimmed)))
    } else {
        Err(PgrepError::InvalidPidfile("empty file".to_string()))
    }
}

/// 检查 PID 文件是否被锁定
///
/// 使用 fcntl F_GETLK 检查文件是否有写锁。
///
/// # 参数
///
/// * `path` - PID 文件路径
///
/// # 返回
///
/// 成功时返回 true（已锁定）或 false（未锁定），失败时返回错误
///
/// # 需求
///
/// - 需求 5.2: 检查 PID 文件是否被锁定
pub fn is_pidfile_locked<P: AsRef<Path>>(path: P) -> Result<bool> {
    let file = File::open(path.as_ref())?;
    let fd = file.as_raw_fd();

    // 使用 fcntl F_GETLK 检查锁
    let mut flock = libc::flock {
        l_type: libc::F_WRLCK as i16,
        l_whence: libc::SEEK_SET as i16,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };

    let result = unsafe { libc::fcntl(fd, libc::F_GETLK, &mut flock) };

    if result == -1 {
        return Err(std::io::Error::last_os_error().into());
    }

    // 如果 l_type 变为 F_UNLCK，说明没有锁
    // 如果 l_type 仍然是 F_WRLCK 或 F_RDLCK，说明有锁
    Ok(flock.l_type != libc::F_UNLCK as i16)
}

/// 从 PID 文件读取 PID 并可选地检查锁定状态
///
/// # 参数
///
/// * `path` - PID 文件路径
/// * `check_lock` - 是否检查锁定状态
///
/// # 返回
///
/// 成功时返回 PID，失败时返回错误
///
/// # 需求
///
/// - 需求 5.1: 从 PID 文件读取进程 ID
/// - 需求 5.2: 检查 PID 文件是否被锁定
pub fn read_pidfile_with_lock_check<P: AsRef<Path>>(path: P, check_lock: bool) -> Result<i32> {
    // 如果需要检查锁定，先检查
    if check_lock && !is_pidfile_locked(path.as_ref())? {
        return Err(PgrepError::PidfileNotLocked);
    }

    // 读取 PID
    read_pidfile(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_read_pidfile_valid() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "12345").unwrap();

        let pid = read_pidfile(file.path()).unwrap();
        assert_eq!(pid, 12345);
    }

    #[test]
    fn test_read_pidfile_with_whitespace() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "  67890  ").unwrap();

        let pid = read_pidfile(file.path()).unwrap();
        assert_eq!(pid, 67890);
    }

    #[test]
    fn test_read_pidfile_invalid_content() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "not_a_number").unwrap();

        let result = read_pidfile(file.path());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PgrepError::InvalidPidfile(_)));
    }

    #[test]
    fn test_read_pidfile_empty() {
        let file = NamedTempFile::new().unwrap();

        let result = read_pidfile(file.path());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PgrepError::InvalidPidfile(_)));
    }

    #[test]
    fn test_read_pidfile_not_found() {
        let result = read_pidfile("/nonexistent/path/to/pidfile");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PgrepError::Io(_)));
    }

    #[test]
    fn test_is_pidfile_locked_unlocked() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "12345").unwrap();

        // 未锁定的文件应该返回 false
        let locked = is_pidfile_locked(file.path()).unwrap();
        assert!(!locked);
    }

    #[test]
    fn test_read_pidfile_with_lock_check_unlocked() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "12345").unwrap();

        // 检查锁定时，未锁定的文件应该返回错误
        let result = read_pidfile_with_lock_check(file.path(), true);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PgrepError::PidfileNotLocked));
    }

    #[test]
    fn test_read_pidfile_with_lock_check_no_check() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "12345").unwrap();

        // 不检查锁定时，应该正常读取
        let pid = read_pidfile_with_lock_check(file.path(), false).unwrap();
        assert_eq!(pid, 12345);
    }

    #[test]
    fn test_read_pidfile_multiple_lines() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "11111").unwrap();
        writeln!(file, "22222").unwrap();

        // 应该只读取第一行
        let pid = read_pidfile(file.path()).unwrap();
        assert_eq!(pid, 11111);
    }

    #[test]
    fn test_read_pidfile_negative_pid() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "-1").unwrap();

        let pid = read_pidfile(file.path()).unwrap();
        assert_eq!(pid, -1);
    }
}
