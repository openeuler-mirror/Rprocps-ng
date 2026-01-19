//! ps 默认行为兼容性测试
//!
//! 测试无参数时的默认行为。
//!
//! ## API 选择说明
//!
//! 这些测试使用 `compare_header`，因为默认输出包含动态数据（PID、进程列表）。
//! 我们验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出内容。

use compat_test::Comparator;

/// 测试 `ps` - 无参数时的默认行为
///
/// 默认情况下，ps 显示与当前终端关联的进程。
#[test]
fn test_default() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_default", &[]);
}
