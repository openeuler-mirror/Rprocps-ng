//! w -h 选项兼容性测试
//!
//! 测试 w 命令 -h/--no-header 选项与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{CompareMode, run_compat_test};

/// 测试 -h 选项不显示标题行
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（不包含标题行）
/// - 标准错误一致
#[test]
fn test_no_header() {
    run_compat_test(
        "test_no_header",
        &["-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
