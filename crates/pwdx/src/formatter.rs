//! 输出格式化模块
//!
//! 负责将查询结果格式化为符合原生 pwdx 输出格式的字符串。

use crate::types::CwdResult;

/// 格式化结果列表
///
/// 将多个查询结果格式化为字符串，每个结果占一行。
///
/// # 参数
///
/// * `results` - 查询结果列表
///
/// # 返回
///
/// 格式化后的字符串，每个结果后都有换行符
#[allow(dead_code)]
pub fn format_results(results: &[CwdResult]) -> String {
    results
        .iter()
        .map(format_single_result)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// 格式化单个结果
///
/// 根据结果类型生成相应的输出字符串。
///
/// # 参数
///
/// * `result` - 单个查询结果
///
/// # 返回
///
/// 格式化后的字符串（不包含换行符）
///
/// # 格式
///
/// - Success: "pid: /path/to/cwd"
/// - NotFound: "pid: No such process"
/// - PermissionDenied: "pid: Permission denied"
/// - Error: "pid: error_message"
#[allow(dead_code)]
fn format_single_result(result: &CwdResult) -> String {
    match result {
        CwdResult::Success { pid, cwd } => format!("{}: {}", pid, cwd),
        CwdResult::NotFound { pid } => format!("{}: No such process", pid),
        CwdResult::PermissionDenied { pid } => format!("{}: Permission denied", pid),
        CwdResult::Error { pid, message } => format!("{}: {}", pid, message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_success_result() {
        let result = CwdResult::Success {
            pid: 1234,
            cwd: "/home/user".to_string(),
        };
        assert_eq!(format_single_result(&result), "1234: /home/user");
    }

    #[test]
    fn test_format_not_found_result() {
        let result = CwdResult::NotFound { pid: 9999 };
        assert_eq!(format_single_result(&result), "9999: No such process");
    }

    #[test]
    fn test_format_permission_denied_result() {
        let result = CwdResult::PermissionDenied { pid: 1 };
        assert_eq!(format_single_result(&result), "1: Permission denied");
    }

    #[test]
    fn test_format_error_result() {
        let result = CwdResult::Error {
            pid: 5678,
            message: "Invalid symbolic link".to_string(),
        };
        assert_eq!(format_single_result(&result), "5678: Invalid symbolic link");
    }

    #[test]
    fn test_format_multiple_results() {
        let results = vec![
            CwdResult::Success {
                pid: 1,
                cwd: "/".to_string(),
            },
            CwdResult::NotFound { pid: 9999 },
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
            },
        ];
        let output = format_results(&results);
        assert_eq!(output, "1: /\n9999: No such process\n1234: /home/user\n");
    }

    #[test]
    fn test_format_single_result_list() {
        let results = vec![CwdResult::Success {
            pid: 1,
            cwd: "/".to_string(),
        }];
        let output = format_results(&results);
        assert_eq!(output, "1: /\n");
    }

    #[test]
    fn test_format_empty_results() {
        let results: Vec<CwdResult> = vec![];
        let output = format_results(&results);
        assert_eq!(output, "\n");
    }

    #[test]
    fn test_format_all_error_types() {
        let results = vec![
            CwdResult::Success {
                pid: 1,
                cwd: "/".to_string(),
            },
            CwdResult::NotFound { pid: 2 },
            CwdResult::PermissionDenied { pid: 3 },
            CwdResult::Error {
                pid: 4,
                message: "Custom error".to_string(),
            },
        ];
        let output = format_results(&results);
        assert_eq!(
            output,
            "1: /\n2: No such process\n3: Permission denied\n4: Custom error\n"
        );
    }
}
