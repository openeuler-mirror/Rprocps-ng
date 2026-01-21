//! 核心类型定义
//!
//! 定义 snice 命令使用的核心数据类型。
//! 复用 skill 的选择条件和匹配进程类型。

// 复用 skill 的类型定义
pub use skill::types::{MatchedProcess, SelectCriteria};

/// Nice 值最小值（最高优先级）
///
/// Linux 系统中 nice 值的最小值为 -20，表示最高优先级。
/// 只有 root 用户或具有 CAP_SYS_NICE 能力的进程才能设置负 nice 值。
pub const NICE_MIN: i32 = -20;

/// Nice 值最大值（最低优先级）
///
/// Linux 系统中 nice 值的最大值为 19，表示最低优先级。
/// 任何用户都可以将自己的进程 nice 值增加到此值。
pub const NICE_MAX: i32 = 19;

/// Nice 值默认值
///
/// snice 命令的默认 nice 值为 4，与原生 procps-ng snice 一致。
/// 正值表示降低进程优先级。
pub const NICE_DEFAULT: i32 = 4;

/// 检查 nice 值是否在有效范围内
///
/// # 参数
///
/// * `nice` - 要检查的 nice 值
///
/// # 返回值
///
/// * `true` - nice 值在 [-20, 19] 范围内
/// * `false` - nice 值超出有效范围
///
/// # 示例
///
/// ```
/// use snice::types::is_valid_nice;
///
/// assert!(is_valid_nice(0));
/// assert!(is_valid_nice(-20));
/// assert!(is_valid_nice(19));
/// assert!(!is_valid_nice(-21));
/// assert!(!is_valid_nice(20));
/// ```
#[inline]
pub fn is_valid_nice(nice: i32) -> bool {
    (NICE_MIN..=NICE_MAX).contains(&nice)
}

/// 将 nice 值限制在有效范围内
///
/// # 参数
///
/// * `nice` - 输入的 nice 值
///
/// # 返回值
///
/// 返回限制在 [-20, 19] 范围内的 nice 值。
///
/// # 示例
///
/// ```
/// use snice::types::clamp_nice;
///
/// assert_eq!(clamp_nice(0), 0);
/// assert_eq!(clamp_nice(-30), -20);
/// assert_eq!(clamp_nice(30), 19);
/// ```
#[inline]
pub fn clamp_nice(nice: i32) -> i32 {
    nice.clamp(NICE_MIN, NICE_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试 Nice 值常量正确性
    mod nice_constants_tests {
        use super::*;

        #[test]
        fn test_nice_min_value() {
            // Linux 系统 nice 值最小为 -20
            assert_eq!(NICE_MIN, -20);
        }

        #[test]
        fn test_nice_max_value() {
            // Linux 系统 nice 值最大为 19
            assert_eq!(NICE_MAX, 19);
        }

        #[test]
        fn test_nice_default_value() {
            // snice 默认 nice 值为 4（与上游一致）
            assert_eq!(NICE_DEFAULT, 4);
        }

        #[test]
        fn test_nice_range_is_valid() {
            // 确保范围有效：min < default < max
            const { assert!(NICE_MIN < NICE_DEFAULT) };
            const { assert!(NICE_DEFAULT < NICE_MAX) };
        }

        #[test]
        fn test_nice_range_size() {
            // nice 值范围应为 40 个值（-20 到 19）
            assert_eq!(NICE_MAX - NICE_MIN + 1, 40);
        }
    }

    /// 测试 is_valid_nice 函数
    mod is_valid_nice_tests {
        use super::*;

        #[test]
        fn test_valid_nice_zero() {
            assert!(is_valid_nice(0));
        }

        #[test]
        fn test_valid_nice_min() {
            assert!(is_valid_nice(NICE_MIN));
            assert!(is_valid_nice(-20));
        }

        #[test]
        fn test_valid_nice_max() {
            assert!(is_valid_nice(NICE_MAX));
            assert!(is_valid_nice(19));
        }

        #[test]
        fn test_valid_nice_default() {
            assert!(is_valid_nice(NICE_DEFAULT));
        }

        #[test]
        fn test_valid_nice_positive() {
            for nice in 1..=19 {
                assert!(is_valid_nice(nice), "nice {} 应该有效", nice);
            }
        }

        #[test]
        fn test_valid_nice_negative() {
            for nice in -20..0 {
                assert!(is_valid_nice(nice), "nice {} 应该有效", nice);
            }
        }

        #[test]
        fn test_invalid_nice_below_min() {
            assert!(!is_valid_nice(-21));
            assert!(!is_valid_nice(-100));
            assert!(!is_valid_nice(i32::MIN));
        }

        #[test]
        fn test_invalid_nice_above_max() {
            assert!(!is_valid_nice(20));
            assert!(!is_valid_nice(100));
            assert!(!is_valid_nice(i32::MAX));
        }
    }

    /// 测试 clamp_nice 函数
    mod clamp_nice_tests {
        use super::*;

        #[test]
        fn test_clamp_nice_in_range() {
            assert_eq!(clamp_nice(0), 0);
            assert_eq!(clamp_nice(10), 10);
            assert_eq!(clamp_nice(-10), -10);
        }

        #[test]
        fn test_clamp_nice_at_boundaries() {
            assert_eq!(clamp_nice(NICE_MIN), NICE_MIN);
            assert_eq!(clamp_nice(NICE_MAX), NICE_MAX);
        }

        #[test]
        fn test_clamp_nice_below_min() {
            assert_eq!(clamp_nice(-21), NICE_MIN);
            assert_eq!(clamp_nice(-100), NICE_MIN);
            assert_eq!(clamp_nice(i32::MIN), NICE_MIN);
        }

        #[test]
        fn test_clamp_nice_above_max() {
            assert_eq!(clamp_nice(20), NICE_MAX);
            assert_eq!(clamp_nice(100), NICE_MAX);
            assert_eq!(clamp_nice(i32::MAX), NICE_MAX);
        }
    }

    /// 测试复用的 skill 类型
    mod reexported_types_tests {
        use super::*;

        #[test]
        fn test_select_criteria_available() {
            let criteria = SelectCriteria::new();
            assert!(criteria.is_empty());
        }

        #[test]
        fn test_matched_process_available() {
            let proc = MatchedProcess::new(
                1234,
                "root".to_string(),
                Some("pts/0".to_string()),
                "bash".to_string(),
            );
            assert_eq!(proc.pid, 1234);
            assert_eq!(proc.user, "root");
            assert_eq!(proc.command, "bash");
        }
    }
}
