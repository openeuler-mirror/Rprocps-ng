//! ps 默认行为兼容性测试
//!
//! 测试无参数时的默认行为。
//!
//! 注意：默认输出包含动态数据（PID、进程列表），因此使用 compare_header
//! 来验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 13.1_

use compat_test::Comparator;

/// 测试 `ps` - 无参数时的默认行为
///
/// 默认情况下，ps 显示与当前终端关联的进程。
#[test]
fn test_default() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_default", &[]);
}
