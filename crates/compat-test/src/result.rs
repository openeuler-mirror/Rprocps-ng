//! 对比结果类型
//!
//! 定义对比结果

/// 对比结果
#[derive(Debug, Clone)]
pub struct CompareResult {
    /// 退出码是否匹配
    pub exit_code_match: bool,
    /// 标准输出是否匹配（None 表示未对比）
    pub stdout_match: Option<bool>,
    /// 标准错误是否匹配（None 表示未对比）
    pub stderr_match: Option<bool>,
    /// 标准输出匹配项标签（如“输出表头”），None 表示使用默认“标准输出”
    pub stdout_label: Option<String>,
    /// 重构版本退出码
    pub our_exit_code: i32,
    /// 原生版本退出码
    pub system_exit_code: i32,
    /// 重构版本标准输出
    pub our_stdout: String,
    /// 原生版本标准输出
    pub system_stdout: String,
    /// 重构版本标准错误
    pub our_stderr: String,
    /// 原生版本标准错误
    pub system_stderr: String,
}

impl CompareResult {
    /// 检查是否成功
    pub fn is_success(&self) -> bool {
        if !self.exit_code_match {
            return false;
        }
        if let Some(matched) = self.stdout_match {
            if !matched {
                return false;
            }
        }
        if let Some(matched) = self.stderr_match {
            if !matched {
                return false;
            }
        }
        true
    }

    /// 生成错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: {}\n", args.join(" ")));
        msg.push('\n');

        if !self.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            msg.push_str(&format!("  重构版本: {}\n", self.our_exit_code));
            msg.push_str(&format!("  原生版本: {}\n", self.system_exit_code));
            msg.push('\n');
        }

        if let Some(false) = self.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            msg.push_str(&self.generate_diff(&self.our_stdout, &self.system_stdout));
            msg.push('\n');
        }

        if let Some(false) = self.stderr_match {
            msg.push_str("【标准错误不匹配】\n");
            msg.push_str(&self.generate_diff(&self.our_stderr, &self.system_stderr));
            msg.push('\n');
        }

        msg
    }

    /// 生成差异描述
    fn generate_diff(&self, our: &str, system: &str) -> String {
        let our_lines: Vec<&str> = our.lines().collect();
        let system_lines: Vec<&str> = system.lines().collect();

        let mut diff = String::new();
        diff.push_str(&format!(
            "  行数: {} vs {}\n",
            our_lines.len(),
            system_lines.len()
        ));

        // 找出第一个不同的行
        for (i, (our_line, system_line)) in our_lines.iter().zip(system_lines.iter()).enumerate() {
            if our_line != system_line {
                diff.push_str(&format!("  第 {} 行不同:\n", i + 1));
                diff.push_str(&format!("    重构: {:?}\n", our_line));
                diff.push_str(&format!("    原生: {:?}\n", system_line));
                break;
            }
        }

        // 如果行数不同但内容相同，说明一方有额外的行
        if our_lines.len() != system_lines.len() {
            let min_len = our_lines.len().min(system_lines.len());
            if our_lines.len() > min_len {
                diff.push_str(&format!(
                    "  重构版本有额外的行 (从第 {} 行开始)\n",
                    min_len + 1
                ));
                for line in &our_lines[min_len..] {
                    diff.push_str(&format!("    {:?}\n", line));
                }
            } else {
                diff.push_str(&format!(
                    "  原生版本有额外的行 (从第 {} 行开始)\n",
                    min_len + 1
                ));
                for line in &system_lines[min_len..] {
                    diff.push_str(&format!("    {:?}\n", line));
                }
            }
        }

        diff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_success_all_match() {
        let result = CompareResult {
            exit_code_match: true,
            stdout_match: Some(true),
            stderr_match: Some(true),
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 0,
            our_stdout: "out".to_string(),
            system_stdout: "out".to_string(),
            our_stderr: "err".to_string(),
            system_stderr: "err".to_string(),
        };
        assert!(result.is_success());
    }

    #[test]
    fn test_is_success_exit_code_mismatch() {
        let result = CompareResult {
            exit_code_match: false,
            stdout_match: Some(true),
            stderr_match: Some(true),
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 1,
            our_stdout: "out".to_string(),
            system_stdout: "out".to_string(),
            our_stderr: "err".to_string(),
            system_stderr: "err".to_string(),
        };
        assert!(!result.is_success());
    }

    #[test]
    fn test_is_success_stdout_mismatch() {
        let result = CompareResult {
            exit_code_match: true,
            stdout_match: Some(false),
            stderr_match: Some(true),
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 0,
            our_stdout: "out1".to_string(),
            system_stdout: "out2".to_string(),
            our_stderr: "err".to_string(),
            system_stderr: "err".to_string(),
        };
        assert!(!result.is_success());
    }

    #[test]
    fn test_is_success_stderr_mismatch() {
        let result = CompareResult {
            exit_code_match: true,
            stdout_match: Some(true),
            stderr_match: Some(false),
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 0,
            our_stdout: "out".to_string(),
            system_stdout: "out".to_string(),
            our_stderr: "err1".to_string(),
            system_stderr: "err2".to_string(),
        };
        assert!(!result.is_success());
    }

    #[test]
    fn test_is_success_stdout_only() {
        let result = CompareResult {
            exit_code_match: true,
            stdout_match: Some(true),
            stderr_match: None,
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 0,
            our_stdout: "out".to_string(),
            system_stdout: "out".to_string(),
            our_stderr: "err1".to_string(),
            system_stderr: "err2".to_string(),
        };
        assert!(result.is_success());
    }

    #[test]
    fn test_is_success_stderr_only() {
        let result = CompareResult {
            exit_code_match: true,
            stdout_match: None,
            stderr_match: Some(true),
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 0,
            our_stdout: "out1".to_string(),
            system_stdout: "out2".to_string(),
            our_stderr: "err".to_string(),
            system_stderr: "err".to_string(),
        };
        assert!(result.is_success());
    }

    #[test]
    fn test_error_message_contains_test_name() {
        let result = CompareResult {
            exit_code_match: false,
            stdout_match: None,
            stderr_match: None,
            stdout_label: None,
            our_exit_code: 0,
            system_exit_code: 1,
            our_stdout: String::new(),
            system_stdout: String::new(),
            our_stderr: String::new(),
            system_stderr: String::new(),
        };
        let msg = result.error_message("test_foo", &["-a", "-b"]);
        assert!(msg.contains("test_foo"));
        assert!(msg.contains("-a -b"));
        assert!(msg.contains("退出码不匹配"));
    }
}
