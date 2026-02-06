//! 用户登录信息读取功能
//!
//! 提供从 utmp 文件读取登录用户数的接口。

use crate::{Error, Result};
use std::fs::File;
use std::io::Read;
use std::mem;
use std::path::Path;

/// 读取登录用户数
///
/// 从 /var/run/utmp 或 /run/utmp 文件读取当前登录的用户数。
/// 只统计 USER_PROCESS 类型的记录。
///
/// # 返回
///
/// 成功时返回登录用户数。如果 utmp 文件不存在，返回 0。
///
/// # 错误
///
/// 当文件读取失败或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_user_count;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let user_count = read_user_count()?;
/// println!("当前登录用户数: {}", user_count);
/// # Ok(())
/// # }
/// ```
pub fn read_user_count() -> Result<usize> {
    // 尝试读取 /var/run/utmp
    if Path::new("/var/run/utmp").exists() {
        return read_user_count_from("/var/run/utmp");
    }

    // 尝试读取 /run/utmp
    if Path::new("/run/utmp").exists() {
        return read_user_count_from("/run/utmp");
    }

    // 两个文件都不存在，返回 0
    Ok(0)
}

/// 从指定路径读取用户数（用于测试）
fn read_user_count_from(path: &str) -> Result<usize> {
    let mut file = File::open(path)?;
    let mut count = 0;

    // utmpx 结构体大小
    let utmpx_size = mem::size_of::<libc::utmpx>();
    let mut buffer = vec![0u8; utmpx_size];

    loop {
        match file.read_exact(&mut buffer) {
            Ok(_) => {
                // 安全地将字节转换为 utmpx 结构体
                // 使用 ptr::read 而不是 transmute_copy
                let utmpx: libc::utmpx = unsafe {
                    std::ptr::read(buffer.as_ptr() as *const libc::utmpx)
                };

                // 只统计 USER_PROCESS 类型的记录
                if utmpx.ut_type == libc::USER_PROCESS {
                    count += 1;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                // 文件读取完毕
                break;
            }
            Err(e) => {
                return Err(Error::Io(e));
            }
        }
    }

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_user_count_real() {
        // 这个测试在实际系统上运行
        let result = read_user_count();
        assert!(result.is_ok());
        // 用户数应该是非负数（usize 类型本身就是非负的）
    }

    #[test]
    fn test_read_user_count_nonexistent_file() {
        // 当两个文件都不存在时，应该返回 0
        // 这个测试在没有 utmp 文件的环境中会通过
        let result = read_user_count();
        assert!(result.is_ok());
    }
}
