//! 对比器
//!
//! 核心对比逻辑实现

use crate::{CommandResult, CompareResult};

/// 对比器
pub struct Comparator;

impl Comparator {
    /// 创建新的对比器
    pub fn new() -> Self {
        Self
    }

    /// 对比退出码、标准输出和标准错误
    pub fn compare_all(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our.stdout == system.stdout),
            stderr_match: Some(our.stderr == system.stderr),
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }

    /// 对比退出码和标准输出
    pub fn compare_stdout(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our.stdout == system.stdout),
            stderr_match: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }

    /// 对比退出码和标准错误
    pub fn compare_stderr(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: None,
            stderr_match: Some(our.stderr == system.stderr),
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }
}

impl Default for Comparator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_result(stdout: &str, stderr: &str, exit_code: i32) -> CommandResult {
        CommandResult::new(stdout.to_string(), stderr.to_string(), exit_code)
    }

    #[test]
    fn test_compare_all_success() {
        let comparator = Comparator::new();
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 0);
        let result = comparator.compare_all(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_compare_all_stdout_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(false));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_compare_all_stderr_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(false));
    }

    #[test]
    fn test_compare_all_exit_code_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_compare_stdout_ignores_stderr() {
        let comparator = Comparator::new();
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.compare_stdout(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, None);
    }

    #[test]
    fn test_compare_stdout_fails_on_stdout_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.compare_stdout(&our, &system);
        assert!(!result.is_success());
        assert_eq!(result.stdout_match, Some(false));
    }

    #[test]
    fn test_compare_stderr_ignores_stdout() {
        let comparator = Comparator::new();
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.compare_stderr(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, None);
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_compare_stderr_fails_on_stderr_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.compare_stderr(&our, &system);
        assert!(!result.is_success());
        assert_eq!(result.stderr_match, Some(false));
    }

    #[test]
    fn test_compare_stdout_fails_on_exit_code_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.compare_stdout(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_compare_stderr_fails_on_exit_code_mismatch() {
        let comparator = Comparator::new();
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.compare_stderr(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }
}
