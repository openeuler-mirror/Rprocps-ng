//! 数据标准化器
//!
//! 处理动态数据，如时间戳、PID、内存地址等，使其可以进行一致性比较

use regex::Regex;
use std::collections::HashMap;

/// 标准化器
///
/// 将动态数据替换为占位符，使输出可以进行一致性比较
#[derive(Debug, Clone)]
pub struct Normalizer {
    /// 时间戳模式列表
    timestamp_patterns: Vec<Regex>,
    /// PID 模式
    pid_pattern: Option<Regex>,
    /// 内存地址模式
    address_pattern: Option<Regex>,
    /// 自定义替换规则
    custom_patterns: Vec<(Regex, String)>,
    /// 是否启用时间戳标准化
    pub normalize_timestamps: bool,
    /// 是否启用 PID 标准化
    pub normalize_pids: bool,
    /// 是否启用内存地址标准化
    pub normalize_addresses: bool,
}

impl Normalizer {
    /// 创建新的标准化器
    pub fn new() -> Self {
        Self {
            timestamp_patterns: vec![
                // HH:MM:SS 格式
                Regex::new(r"\b\d{2}:\d{2}:\d{2}\b").unwrap(),
                // YYYY-MM-DD HH:MM:SS 格式
                Regex::new(r"\b\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\b").unwrap(),
                // Unix 时间戳（10位数字）
                Regex::new(r"\b\d{10}\b").unwrap(),
                // 相对时间（如 "2 days ago"）
                Regex::new(r"\b\d+\s+(second|minute|hour|day|week|month|year)s?\s+ago\b").unwrap(),
            ],
            pid_pattern: Some(Regex::new(r"\b\d{1,7}\b").unwrap()), // PID 通常是 1-7 位数字
            address_pattern: Some(Regex::new(r"\b0x[0-9a-fA-F]+\b").unwrap()),
            custom_patterns: Vec::new(),
            normalize_timestamps: true,
            normalize_pids: false, // 默认不标准化 PID，因为可能误判
            normalize_addresses: false,
        }
    }

    /// 启用时间戳标准化
    pub fn normalize_timestamps(mut self, enable: bool) -> Self {
        self.normalize_timestamps = enable;
        self
    }

    /// 启用 PID 标准化
    pub fn normalize_pids(mut self, enable: bool) -> Self {
        self.normalize_pids = enable;
        self
    }

    /// 启用内存地址标准化
    pub fn normalize_addresses(mut self, enable: bool) -> Self {
        self.normalize_addresses = enable;
        self
    }

    /// 添加自定义标准化规则
    pub fn add_pattern(mut self, pattern: &str, replacement: &str) -> Result<Self, regex::Error> {
        let regex = Regex::new(pattern)?;
        self.custom_patterns.push((regex, replacement.to_string()));
        Ok(self)
    }

    /// 标准化文本
    pub fn normalize(&self, text: &str) -> String {
        let mut result = text.to_string();

        // 标准化时间戳
        if self.normalize_timestamps {
            for (i, pattern) in self.timestamp_patterns.iter().enumerate() {
                result = pattern
                    .replace_all(&result, format!("<TIMESTAMP_{i}>"))
                    .to_string();
            }
        }

        // 标准化 PID
        if self.normalize_pids {
            if let Some(ref pattern) = self.pid_pattern {
                result = pattern.replace_all(&result, "<PID>").to_string();
            }
        }

        // 标准化内存地址
        if self.normalize_addresses {
            if let Some(ref pattern) = self.address_pattern {
                result = pattern.replace_all(&result, "<ADDR>").to_string();
            }
        }

        // 应用自定义规则
        for (pattern, replacement) in &self.custom_patterns {
            result = pattern
                .replace_all(&result, replacement.as_str())
                .to_string();
        }

        result
    }

    /// 标准化并比较两个文本
    pub fn normalize_and_compare(&self, text1: &str, text2: &str) -> bool {
        let normalized1 = self.normalize(text1);
        let normalized2 = self.normalize(text2);
        normalized1 == normalized2
    }
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new()
    }
}

/// PID 映射器
///
/// 维护 PID 的映射关系，用于比较包含 PID 的输出
#[derive(Debug, Clone)]
pub struct PidMapper {
    /// PID 映射表：native PID -> rust PID
    mapping: HashMap<String, String>,
    /// 是否自动建立映射
    auto_map: bool,
}

impl PidMapper {
    /// 创建新的 PID 映射器
    pub fn new() -> Self {
        Self {
            mapping: HashMap::new(),
            auto_map: true,
        }
    }

    /// 启用自动映射
    pub fn auto_map(mut self, enable: bool) -> Self {
        self.auto_map = enable;
        self
    }

    /// 添加 PID 映射
    pub fn add_mapping(&mut self, native_pid: &str, rust_pid: &str) {
        self.mapping
            .insert(native_pid.to_string(), rust_pid.to_string());
    }

    /// 从两个输出中自动建立 PID 映射
    pub fn build_mapping(&mut self, native: &str, rust: &str) {
        let pid_pattern = Regex::new(r"\b\d{1,7}\b").unwrap();

        let native_pids: Vec<&str> = pid_pattern.find_iter(native).map(|m| m.as_str()).collect();
        let rust_pids: Vec<&str> = pid_pattern.find_iter(rust).map(|m| m.as_str()).collect();

        // 假设 PID 出现的顺序相同
        for (native_pid, rust_pid) in native_pids.iter().zip(rust_pids.iter()) {
            self.add_mapping(native_pid, rust_pid);
        }
    }

    /// 使用映射替换 PID
    pub fn map_pids(&self, text: &str) -> String {
        let mut result = text.to_string();
        for (native_pid, rust_pid) in &self.mapping {
            result = result.replace(rust_pid, native_pid);
        }
        result
    }
}

impl Default for PidMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_timestamps() {
        let normalizer = Normalizer::new().normalize_timestamps(true);

        let text1 = "Process started at 12:34:56";
        let text2 = "Process started at 12:35:01";

        let norm1 = normalizer.normalize(text1);
        let norm2 = normalizer.normalize(text2);

        assert_eq!(norm1, norm2);
        assert!(norm1.contains("<TIMESTAMP_0>"));
    }

    #[test]
    fn test_normalize_pids() {
        let normalizer = Normalizer::new().normalize_pids(true);

        let text1 = "Process 12345 is running";
        let text2 = "Process 67890 is running";

        assert!(normalizer.normalize_and_compare(text1, text2));
    }

    #[test]
    fn test_normalize_addresses() {
        let normalizer = Normalizer::new().normalize_addresses(true);

        let text1 = "Memory at 0x7fff1234";
        let text2 = "Memory at 0x7fff5678";

        assert!(normalizer.normalize_and_compare(text1, text2));
    }

    #[test]
    fn test_custom_pattern() {
        let normalizer = Normalizer::new()
            .add_pattern(r"\buser\d+\b", "<USER>")
            .unwrap();

        let text1 = "Logged in as user123";
        let text2 = "Logged in as user456";

        assert!(normalizer.normalize_and_compare(text1, text2));
    }

    #[test]
    fn test_multiple_timestamps() {
        let normalizer = Normalizer::new().normalize_timestamps(true);

        let text = "Started at 10:00:00, ended at 10:05:30";
        let normalized = normalizer.normalize(text);

        assert!(normalized.contains("<TIMESTAMP_0>"));
        assert_eq!(
            normalized.matches("<TIMESTAMP_0>").count(),
            2,
            "Should replace both timestamps"
        );
    }

    #[test]
    fn test_pid_mapper() {
        let mut mapper = PidMapper::new();
        mapper.add_mapping("1234", "5678");

        let text = "Process 5678 is running";
        let mapped = mapper.map_pids(text);

        assert_eq!(mapped, "Process 1234 is running");
    }

    #[test]
    fn test_pid_mapper_auto_build() {
        let mut mapper = PidMapper::new();

        let native = "Process 1234 and 5678";
        let rust = "Process 9999 and 8888";

        mapper.build_mapping(native, rust);

        let mapped = mapper.map_pids(rust);
        assert_eq!(mapped, native);
    }

    #[test]
    fn test_no_normalization() {
        let normalizer = Normalizer::new()
            .normalize_timestamps(false)
            .normalize_pids(false)
            .normalize_addresses(false);

        let text = "Process 1234 at 12:34:56 (0x7fff)";
        let normalized = normalizer.normalize(text);

        assert_eq!(normalized, text, "Should not change anything");
    }
}
