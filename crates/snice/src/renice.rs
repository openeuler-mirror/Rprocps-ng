//! 优先级调整模块
//!
//! 使用 libc 系统调用调整进程优先级。
//!
//! # 概述
//!
//! 本模块提供 [`Renicer`] 结构，用于调整进程的 nice 值（优先级）。
//! nice 值范围为 -20（最高优先级）到 19（最低优先级）。
//!
//! # 权限要求
//!
//! - 正 nice 值（降低优先级）：任何用户都可以对自己的进程执行
//! - 负 nice 值（提高优先级）：需要 root 权限或 CAP_SYS_NICE 能力
//!
//! # 示例
//!
//! ```no_run
//! use snice::renice::Renicer;
//!
//! // 获取当前进程的优先级
//! let pid = std::process::id() as i32;
//! let current_nice = Renicer::get_priority(pid).unwrap();
//!
//! // 调整优先级（增加 nice 值，降低优先级）
//! Renicer::renice(pid, 5).unwrap();
//! ```

use crate::error::SniceError;
use crate::types::{is_valid_nice, MatchedProcess, NICE_MAX, NICE_MIN};

/// 优先级调整结果
///
/// 记录单个进程优先级调整的结果。
#[derive(Debug, Clone)]
pub struct ReniceResult {
    /// 进程 ID
    pub pid: i32,
    /// 调整前的 nice 值（如果获取成功）
    pub old_nice: Option<i32>,
    /// 调整后的 nice 值（如果调整成功）
    pub new_nice: Option<i32>,
    /// 错误信息（如果调整失败）
    pub error: Option<String>,
}

impl ReniceResult {
    /// 创建成功的结果
    pub fn success(pid: i32, old_nice: i32, new_nice: i32) -> Self {
        Self {
            pid,
            old_nice: Some(old_nice),
            new_nice: Some(new_nice),
            error: None,
        }
    }

    /// 创建失败的结果
    pub fn failure(pid: i32, old_nice: Option<i32>, error: String) -> Self {
        Self {
            pid,
            old_nice,
            new_nice: None,
            error: Some(error),
        }
    }

    /// 检查是否成功
    pub fn is_success(&self) -> bool {
        self.error.is_none() && self.new_nice.is_some()
    }
}

/// 优先级调整器
///
/// 使用 libc::setpriority 系统调用调整进程优先级。
/// nice 值范围为 -20（最高优先级）到 19（最低优先级）。
///
/// # 设计说明
///
/// `Renicer` 是一个无状态的工具结构，所有方法都是关联函数（静态方法）。
/// 这种设计使得调用更加简洁，无需创建实例。
///
/// # 系统调用
///
/// - `getpriority(PRIO_PROCESS, pid)`: 获取进程当前优先级
/// - `setpriority(PRIO_PROCESS, pid, nice)`: 设置进程优先级
///
/// # 错误处理
///
/// - `ESRCH`: 进程不存在 -> `SniceError::NoSuchProcess`
/// - `EPERM`: 权限不足 -> `SniceError::PermissionDenied`
/// - `EACCES`: 访问被拒绝 -> `SniceError::PermissionDenied`
pub struct Renicer;

impl Renicer {
    /// 获取进程当前优先级（nice 值）
    ///
    /// 使用 `getpriority(PRIO_PROCESS, pid)` 系统调用获取进程的当前 nice 值。
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID。如果为 0，则获取当前进程的优先级。
    ///
    /// # 返回值
    ///
    /// * `Ok(i32)` - 当前 nice 值（范围 -20 到 19）
    /// * `Err(SniceError::NoSuchProcess)` - 进程不存在
    /// * `Err(SniceError::PermissionDenied)` - 权限不足
    ///
    /// # 注意
    ///
    /// `getpriority` 的返回值可能是 -1，这既可能是错误也可能是有效的 nice 值。
    /// 因此需要在调用前清除 errno，并在返回 -1 时检查 errno 来区分。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use snice::renice::Renicer;
    ///
    /// let pid = std::process::id() as i32;
    /// match Renicer::get_priority(pid) {
    ///     Ok(nice) => println!("当前 nice 值: {}", nice),
    ///     Err(e) => eprintln!("获取失败: {}", e),
    /// }
    /// ```
    pub fn get_priority(pid: i32) -> Result<i32, SniceError> {
        // 清除 errno，因为 getpriority 可能返回 -1 作为有效值
        unsafe {
            *libc::__errno_location() = 0;
        }

        let priority = unsafe { libc::getpriority(libc::PRIO_PROCESS, pid as libc::id_t) };

        // 检查是否有错误
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        if priority == -1 && errno != 0 {
            return Err(Self::map_errno_to_error(pid, errno));
        }

        Ok(priority)
    }

    /// 调整进程优先级
    ///
    /// 使用 `setpriority(PRIO_PROCESS, pid, nice_value)` 系统调用设置进程的 nice 值。
    ///
    /// # 参数
    ///
    /// * `pid` - 进程 ID。如果为 0，则调整当前进程的优先级。
    /// * `nice_value` - 目标 nice 值（范围 -20 到 19）
    ///
    /// # 返回值
    ///
    /// * `Ok(())` - 成功调整优先级
    /// * `Err(SniceError::InvalidNice)` - nice 值超出有效范围
    /// * `Err(SniceError::NoSuchProcess)` - 进程不存在
    /// * `Err(SniceError::PermissionDenied)` - 权限不足
    ///
    /// # 权限要求
    ///
    /// - 增加 nice 值（降低优先级）：任何用户都可以对自己的进程执行
    /// - 减少 nice 值（提高优先级）：需要 root 权限或 CAP_SYS_NICE 能力
    /// - 调整其他用户的进程：需要 root 权限
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use snice::renice::Renicer;
    ///
    /// let pid = std::process::id() as i32;
    /// // 降低优先级（增加 nice 值）
    /// Renicer::renice(pid, 10).unwrap();
    /// ```
    pub fn renice(pid: i32, nice_value: i32) -> Result<(), SniceError> {
        // 验证 nice 值范围
        if !is_valid_nice(nice_value) {
            return Err(SniceError::InvalidNice(nice_value));
        }

        let result = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as libc::id_t, nice_value) };

        if result == -1 {
            let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            return Err(Self::map_errno_to_error(pid, errno));
        }

        Ok(())
    }

    /// 批量调整进程优先级
    ///
    /// 对多个进程批量调整优先级，返回每个进程的调整结果。
    ///
    /// # 参数
    ///
    /// * `processes` - 要调整的进程列表
    /// * `nice_value` - 目标 nice 值
    /// * `verbose` - 是否记录详细信息（包括调整前后的 nice 值）
    ///
    /// # 返回值
    ///
    /// 返回每个进程的调整结果列表。即使部分进程调整失败，也会继续处理其他进程。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use snice::renice::Renicer;
    /// use snice::types::MatchedProcess;
    ///
    /// let processes = vec![
    ///     MatchedProcess::new(1234, "user".to_string(), None, "bash".to_string()),
    ///     MatchedProcess::new(5678, "user".to_string(), None, "vim".to_string()),
    /// ];
    ///
    /// let results = Renicer::renice_all(&processes, 5, true);
    /// for result in results {
    ///     if result.is_success() {
    ///         println!("PID {} 调整成功", result.pid);
    ///     } else {
    ///         println!("PID {} 调整失败: {:?}", result.pid, result.error);
    ///     }
    /// }
    /// ```
    pub fn renice_all(
        processes: &[MatchedProcess],
        nice_value: i32,
        verbose: bool,
    ) -> Vec<ReniceResult> {
        let mut results = Vec::with_capacity(processes.len());

        for process in processes {
            let pid = process.pid;

            // 如果需要详细输出，先获取当前优先级
            let old_nice = if verbose {
                Self::get_priority(pid).ok()
            } else {
                None
            };

            // 尝试调整优先级
            match Self::renice(pid, nice_value) {
                Ok(()) => {
                    // 调整成功，获取新的优先级（用于验证）
                    let new_nice = if verbose {
                        Self::get_priority(pid).unwrap_or(nice_value)
                    } else {
                        nice_value
                    };
                    results.push(ReniceResult::success(
                        pid,
                        old_nice.unwrap_or(0),
                        new_nice,
                    ));
                }
                Err(e) => {
                    results.push(ReniceResult::failure(pid, old_nice, e.to_string()));
                }
            }
        }

        results
    }

    /// 将 errno 映射到 SniceError
    fn map_errno_to_error(pid: i32, errno: i32) -> SniceError {
        match errno {
            libc::ESRCH => SniceError::NoSuchProcess { pid },
            libc::EPERM | libc::EACCES => SniceError::PermissionDenied { pid },
            _ => SniceError::Io(std::io::Error::from_raw_os_error(errno)),
        }
    }

    /// 验证 nice 值是否在有效范围内
    ///
    /// # 参数
    ///
    /// * `nice` - 要验证的 nice 值
    ///
    /// # 返回值
    ///
    /// * `Ok(i32)` - 有效的 nice 值
    /// * `Err(SniceError::InvalidNice)` - nice 值超出范围
    pub fn validate_nice(nice: i32) -> Result<i32, SniceError> {
        if is_valid_nice(nice) {
            Ok(nice)
        } else {
            Err(SniceError::InvalidNice(nice))
        }
    }

    /// 获取 nice 值的有效范围
    ///
    /// # 返回值
    ///
    /// 返回 (最小值, 最大值) 元组
    pub fn nice_range() -> (i32, i32) {
        (NICE_MIN, NICE_MAX)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// 测试 Renicer 结构和基本功能
    mod renicer_tests {
        use super::*;

        #[test]
        fn test_nice_range() {
            let (min, max) = Renicer::nice_range();
            assert_eq!(min, -20);
            assert_eq!(max, 19);
        }

        #[test]
        fn test_validate_nice_valid_values() {
            // 测试有效范围内的值
            assert!(Renicer::validate_nice(0).is_ok());
            assert!(Renicer::validate_nice(-20).is_ok());
            assert!(Renicer::validate_nice(19).is_ok());
            assert!(Renicer::validate_nice(4).is_ok()); // 默认值
        }

        #[test]
        fn test_validate_nice_invalid_values() {
            // 测试超出范围的值
            assert!(matches!(
                Renicer::validate_nice(-21),
                Err(SniceError::InvalidNice(-21))
            ));
            assert!(matches!(
                Renicer::validate_nice(20),
                Err(SniceError::InvalidNice(20))
            ));
            assert!(matches!(
                Renicer::validate_nice(100),
                Err(SniceError::InvalidNice(100))
            ));
            assert!(matches!(
                Renicer::validate_nice(-100),
                Err(SniceError::InvalidNice(-100))
            ));
        }
    }

    /// 测试 get_priority 方法
    mod get_priority_tests {
        use super::*;

        #[test]
        fn test_get_priority_current_process() {
            // 获取当前进程的优先级
            let pid = std::process::id() as i32;
            let result = Renicer::get_priority(pid);
            assert!(result.is_ok());

            let nice = result.unwrap();
            // nice 值应该在有效范围内
            assert!(nice >= -20 && nice <= 19);
        }

        #[test]
        fn test_get_priority_with_zero_pid() {
            // pid=0 表示当前进程
            let result = Renicer::get_priority(0);
            assert!(result.is_ok());

            let nice = result.unwrap();
            assert!(nice >= -20 && nice <= 19);
        }

        #[test]
        fn test_get_priority_nonexistent_process() {
            // 使用一个不太可能存在的 PID
            let result = Renicer::get_priority(999999);
            assert!(matches!(
                result,
                Err(SniceError::NoSuchProcess { pid: 999999 })
            ));
        }
    }

    /// 测试 renice 方法
    mod renice_tests {
        use super::*;

        #[test]
        fn test_renice_invalid_nice_value() {
            let pid = std::process::id() as i32;

            // 测试超出范围的 nice 值
            assert!(matches!(
                Renicer::renice(pid, -21),
                Err(SniceError::InvalidNice(-21))
            ));
            assert!(matches!(
                Renicer::renice(pid, 20),
                Err(SniceError::InvalidNice(20))
            ));
        }

        #[test]
        fn test_renice_nonexistent_process() {
            // 使用一个不太可能存在的 PID
            let result = Renicer::renice(999999, 5);
            assert!(matches!(
                result,
                Err(SniceError::NoSuchProcess { pid: 999999 })
            ));
        }

        #[test]
        fn test_renice_current_process_increase_nice() {
            // 测试增加当前进程的 nice 值（降低优先级）
            // 这应该总是成功的，因为任何用户都可以降低自己进程的优先级
            let pid = std::process::id() as i32;

            // 先获取当前 nice 值
            let original_nice = Renicer::get_priority(pid).unwrap();

            // 尝试增加 nice 值（如果当前值小于 19）
            if original_nice < 19 {
                let new_nice = (original_nice + 1).min(19);
                let result = Renicer::renice(pid, new_nice);
                assert!(result.is_ok(), "增加 nice 值应该成功");

                // 验证 nice 值已更改
                let current_nice = Renicer::get_priority(pid).unwrap();
                assert_eq!(current_nice, new_nice);

                // 注意：我们不能恢复原来的 nice 值，因为降低 nice 值需要权限
            }
        }

        #[test]
        fn test_renice_boundary_values() {
            let pid = std::process::id() as i32;

            // 测试边界值 19（最大 nice 值）
            let result = Renicer::renice(pid, 19);
            assert!(result.is_ok(), "设置 nice=19 应该成功");

            let current = Renicer::get_priority(pid).unwrap();
            assert_eq!(current, 19);
        }
    }

    /// 测试 renice_all 方法
    mod renice_all_tests {
        use super::*;

        #[test]
        fn test_renice_all_empty_list() {
            let processes: Vec<MatchedProcess> = vec![];
            let results = Renicer::renice_all(&processes, 5, false);
            assert!(results.is_empty());
        }

        #[test]
        fn test_renice_all_with_nonexistent_process() {
            let processes = vec![MatchedProcess::new(
                999999,
                "nobody".to_string(),
                None,
                "nonexistent".to_string(),
            )];

            let results = Renicer::renice_all(&processes, 5, false);
            assert_eq!(results.len(), 1);
            assert!(!results[0].is_success());
            assert!(results[0].error.is_some());
        }

        #[test]
        fn test_renice_all_verbose_mode() {
            let pid = std::process::id() as i32;
            let processes = vec![MatchedProcess::new(
                pid,
                "test".to_string(),
                None,
                "test_process".to_string(),
            )];

            // 先设置一个已知的 nice 值
            let _ = Renicer::renice(pid, 15);

            let results = Renicer::renice_all(&processes, 19, true);
            assert_eq!(results.len(), 1);

            let result = &results[0];
            assert!(result.is_success());
            assert!(result.old_nice.is_some());
            assert!(result.new_nice.is_some());
            assert_eq!(result.new_nice.unwrap(), 19);
        }
    }

    /// 测试 ReniceResult 结构
    mod renice_result_tests {
        use super::*;

        #[test]
        fn test_renice_result_success() {
            let result = ReniceResult::success(1234, 0, 5);
            assert!(result.is_success());
            assert_eq!(result.pid, 1234);
            assert_eq!(result.old_nice, Some(0));
            assert_eq!(result.new_nice, Some(5));
            assert!(result.error.is_none());
        }

        #[test]
        fn test_renice_result_failure() {
            let result = ReniceResult::failure(1234, Some(0), "Permission denied".to_string());
            assert!(!result.is_success());
            assert_eq!(result.pid, 1234);
            assert_eq!(result.old_nice, Some(0));
            assert!(result.new_nice.is_none());
            assert_eq!(result.error, Some("Permission denied".to_string()));
        }

        #[test]
        fn test_renice_result_failure_without_old_nice() {
            let result = ReniceResult::failure(1234, None, "No such process".to_string());
            assert!(!result.is_success());
            assert!(result.old_nice.is_none());
        }
    }

    /// 测试错误映射
    mod error_mapping_tests {
        use super::*;

        #[test]
        fn test_map_errno_esrch() {
            let err = Renicer::map_errno_to_error(1234, libc::ESRCH);
            assert!(matches!(err, SniceError::NoSuchProcess { pid: 1234 }));
        }

        #[test]
        fn test_map_errno_eperm() {
            let err = Renicer::map_errno_to_error(1234, libc::EPERM);
            assert!(matches!(err, SniceError::PermissionDenied { pid: 1234 }));
        }

        #[test]
        fn test_map_errno_eacces() {
            let err = Renicer::map_errno_to_error(1234, libc::EACCES);
            assert!(matches!(err, SniceError::PermissionDenied { pid: 1234 }));
        }

        #[test]
        fn test_map_errno_other() {
            let err = Renicer::map_errno_to_error(1234, libc::EINVAL);
            assert!(matches!(err, SniceError::Io(_)));
        }
    }
}
