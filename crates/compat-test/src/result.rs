//! 对比结果类型
//!
//! 定义单项对比结果和组合对比结果

use crate::CompareMode;

/// 单项对比结果
#[derive(Debug, Clone)]
pub struct SingleCompareResult {
    /// 对比模式
    pub mode: CompareMode,
    /// 是否匹配
    pub matched: bool,
    /// 差异描述（如果不匹配）
    pub diff: Option<String>,
    /// 重构版本的值
    pub our_value: String,
    /// 原生版本的值
    pub system_value: String,
}

impl SingleCompareResult {
    /// 创建成功的对比结果
    pub fn success(mode: CompareMode, our_value: String, system_value: String) -> Self {
        Self {
            mode,
            matched: true,
            diff: None,
            our_value,
            system_value,
        }
    }

    /// 创建失败的对比结果
    pub fn failure(
        mode: CompareMode,
        our_value: String,
        system_value: String,
        diff: String,
    ) -> Self {
        Self {
            mode,
            matched: false,
            diff: Some(diff),
            our_value,
            system_value,
        }
    }

    /// 检查是否匹配
    pub fn is_matched(&self) -> bool {
        self.matched
    }
}

/// 组合对比结果
#[derive(Debug, Clone)]
pub struct CompareResult {
    /// 各项对比结果
    pub results: Vec<SingleCompareResult>,
    /// 是否全部匹配
    pub all_matched: bool,
}

impl CompareResult {
    /// 创建新的对比结果
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
            all_matched: true,
        }
    }

    /// 创建带错误信息的对比结果
    pub fn with_error(error: String) -> Self {
        let mut result = Self::new();
        result.add(SingleCompareResult::failure(
            CompareMode::Interactive,
            String::new(),
            String::new(),
            error,
        ));
        result
    }

    /// 添加单项对比结果
    pub fn add(&mut self, result: SingleCompareResult) {
        if !result.matched {
            self.all_matched = false;
        }
        self.results.push(result);
    }

    /// 检查是否成功
    pub fn is_success(&self) -> bool {
        self.all_matched
    }

    /// 获取所有失败的结果
    pub fn failures(&self) -> Vec<&SingleCompareResult> {
        self.results.iter().filter(|r| !r.matched).collect()
    }

    /// 获取指定模式的结果
    pub fn get_result(&self, mode: CompareMode) -> Option<&SingleCompareResult> {
        self.results.iter().find(|r| r.mode == mode)
    }

    /// 生成错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: {}\n", args.join(" ")));
        msg.push('\n');
        for result in &self.results {
            if !result.matched {
                msg.push_str(&format!("【{}失败】\n", result.mode));
                if let Some(ref diff) = result.diff {
                    msg.push_str(&format!("  差异: {}\n", diff));
                }
                msg.push_str(&format!("  重构版本: {:?}\n", result.our_value));
                msg.push_str(&format!("  原生版本: {:?}\n", result.system_value));
                msg.push('\n');
            }
        }
        msg
    }
}

impl Default for CompareResult {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_compare_result_success() {
        let result = SingleCompareResult::success(
            CompareMode::StdoutExact,
            "value".to_string(),
            "value".to_string(),
        );
        assert!(result.is_matched());
        assert!(result.diff.is_none());
    }

    #[test]
    fn test_single_compare_result_failure() {
        let result = SingleCompareResult::failure(
            CompareMode::StdoutExact,
            "our".to_string(),
            "system".to_string(),
            "diff".to_string(),
        );
        assert!(!result.is_matched());
        assert_eq!(result.diff, Some("diff".to_string()));
    }

    #[test]
    fn test_compare_result_new() {
        let result = CompareResult::new();
        assert!(result.is_success());
        assert!(result.results.is_empty());
    }

    #[test]
    fn test_compare_result_add_success() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::success(
            CompareMode::ExitCode,
            "0".to_string(),
            "0".to_string(),
        ));
        assert!(result.is_success());
        assert_eq!(result.results.len(), 1);
    }

    #[test]
    fn test_compare_result_add_failure() {
        let mut result = CompareResult::new();
        result.add(SingleCompareResult::failure(
            CompareMode::ExitCode,
            "0".to_string(),
            "1".to_string(),
            "不同".to_string(),
        ));
        assert!(!result.is_success());
        assert_eq!(result.failures().len(), 1);
    }
}
