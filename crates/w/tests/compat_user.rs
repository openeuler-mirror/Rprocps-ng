//! w [user] 参数兼容性测试
//!
//! 测试 w 命令用户过滤参数与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{run_compat_test, CompareMode};

/// 测试指定用户参数（root）
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（只显示指定用户的会话）
/// - 标准错误一致
#[test]
fn test_user_filter_root() {
    run_compat_test(
        "test_user_filter_root",
        &["root"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试不存在的用户
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（应该为空或只有标题）
/// - 标准错误一致
#[test]
fn test_user_filter_nonexistent() {
    run_compat_test(
        "test_user_filter_nonexistent",
        &["nonexistentuser12345"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试用户参数与 -h 组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（指定用户，无标题）
/// - 标准错误一致
#[test]
fn test_user_with_no_header() {
    run_compat_test(
        "test_user_with_no_header",
        &["-h", "root"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试用户参数与 -s 组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（指定用户，短格式）
/// - 标准错误一致
#[test]
fn test_user_with_short() {
    run_compat_test(
        "test_user_with_short",
        &["-s", "root"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试用户参数与 -f 组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（指定用户，显示 FROM）
/// - 标准错误一致
#[test]
fn test_user_with_from() {
    run_compat_test(
        "test_user_with_from",
        &["-f", "root"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
