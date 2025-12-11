//! w 默认输出兼容性测试
//!
//! 测试 w 命令默认输出与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{CompareMode, run_compat_test};

/// 测试默认输出与系统命令一致
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（包括列标题、会话数等）
#[test]
fn test_default_output() {
    run_compat_test(
        "test_default_output",
        &[],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
}
