//! 输出格式化模块
//!
//! 提供多种输出格式的支持

use crate::types::{CwdResult, OutputFormat};

/// 格式化器
pub struct Formatter {
    format: OutputFormat,
    quiet: bool,
}

impl Formatter {
    /// 创建新的格式化器
    pub fn new(format: OutputFormat, quiet: bool) -> Self {
        Self { format, quiet }
    }

    /// 格式化并输出结果
    pub fn format_and_print(&self, results: &[CwdResult]) {
        if self.quiet {
            return;
        }

        match self.format {
            OutputFormat::Standard => self.format_standard(results),
            OutputFormat::Json => self.format_json(results),
            OutputFormat::Table => self.format_table(results),
            OutputFormat::PathOnly => self.format_path_only(results),
        }
    }

    /// 标准格式: "pid: /path"
    fn format_standard(&self, results: &[CwdResult]) {
        for result in results {
            match result {
                CwdResult::Success { pid, cwd, .. } => {
                    println!("{pid}: {cwd}");
                }
                CwdResult::NotFound { pid } => {
                    eprintln!("{pid}: No such process");
                }
                CwdResult::PermissionDenied { pid } => {
                    eprintln!("{pid}: Permission denied");
                }
                CwdResult::InvalidSymlink { pid, error } => {
                    eprintln!("{pid}: {error}");
                }
            }
        }
    }

    /// JSON 格式
    fn format_json(&self, results: &[CwdResult]) {
        println!("[");
        for (i, result) in results.iter().enumerate() {
            let comma = if i < results.len() - 1 { "," } else { "" };

            match result {
                CwdResult::Success { pid, cwd, metadata } => {
                    print!("  {{");
                    print!("\"pid\":{pid},");
                    print!("\"cwd\":\"{}\",", escape_json(cwd));
                    print!("\"status\":\"success\"");
                    if let Some(comm) = &metadata.comm {
                        print!(",\"comm\":\"{}\"", escape_json(comm));
                    }
                    if let Some(state) = metadata.state {
                        print!(",\"state\":\"{state}\"");
                    }
                    println!("}}{comma}");
                }
                CwdResult::NotFound { pid } => {
                    println!(
                        "  {{\"pid\":{pid},\"status\":\"not_found\",\"error\":\"No such process\"}}{comma}"
                    );
                }
                CwdResult::PermissionDenied { pid } => {
                    println!("  {{\"pid\":{pid},\"status\":\"permission_denied\",\"error\":\"Permission denied\"}}{comma}");
                }
                CwdResult::InvalidSymlink { pid, error } => {
                    println!(
                        "  {{\"pid\":{},\"status\":\"error\",\"error\":\"{}\"}}{}",
                        pid,
                        escape_json(error),
                        comma
                    );
                }
            }
        }
        println!("]");
    }

    /// 表格格式
    fn format_table(&self, results: &[CwdResult]) {
        // 计算列宽
        let max_pid_width = results
            .iter()
            .map(|r| r.pid().to_string().len())
            .max()
            .unwrap_or(3)
            .max(3);

        // 打印表头
        println!("{:>width$}  STATUS      CWD", "PID", width = max_pid_width);
        println!("{}", "-".repeat(max_pid_width + 60));

        // 打印数据
        for result in results {
            match result {
                CwdResult::Success { pid, cwd, .. } => {
                    println!("{pid:>max_pid_width$}  OK          {cwd}");
                }
                CwdResult::NotFound { pid } => {
                    println!("{pid:>max_pid_width$}  NOT_FOUND   -");
                }
                CwdResult::PermissionDenied { pid } => {
                    println!("{pid:>max_pid_width$}  DENIED      -");
                }
                CwdResult::InvalidSymlink { pid, .. } => {
                    println!("{pid:>max_pid_width$}  ERROR       -");
                }
            }
        }
    }

    /// 只输出路径
    fn format_path_only(&self, results: &[CwdResult]) {
        for result in results {
            if let Some(cwd) = result.cwd() {
                println!("{cwd}");
            }
        }
    }
}

/// 转义 JSON 字符串
fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CwdMetadata;

    #[test]
    fn test_escape_json() {
        assert_eq!(escape_json("hello"), "hello");
        assert_eq!(escape_json("hello\"world"), "hello\\\"world");
        assert_eq!(escape_json("hello\\world"), "hello\\\\world");
        assert_eq!(escape_json("hello\nworld"), "hello\\nworld");
    }

    #[test]
    fn test_formatter_creation() {
        let formatter = Formatter::new(OutputFormat::Standard, false);
        assert_eq!(formatter.format, OutputFormat::Standard);
        assert!(!formatter.quiet);

        let formatter = Formatter::new(OutputFormat::Json, true);
        assert_eq!(formatter.format, OutputFormat::Json);
        assert!(formatter.quiet);
    }

    #[test]
    fn test_quiet_mode() {
        let formatter = Formatter::new(OutputFormat::Standard, true);
        let results = vec![CwdResult::Success {
            pid: 1234,
            cwd: "/home/user".to_string(),
            metadata: CwdMetadata::new(),
        }];

        // 在 quiet 模式下不应该有输出
        // 这个测试只是确保不会 panic
        formatter.format_and_print(&results);
    }
}
