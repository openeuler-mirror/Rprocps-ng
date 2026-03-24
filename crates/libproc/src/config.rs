//! 配置文件支持模块
//!
//! 本模块提供配置文件读取功能,支持从以下位置读取配置:
//! 1. /etc/rprocps.conf (系统级配置)
//! 2. ~/.rprocpsrc (用户级配置)
//!
//! 配置文件格式为简单的 key=value 格式,支持注释(#开头)和空行。
//!
//! # 示例配置文件
//!
//! ```text
//! # Rprocps-ng 配置文件
//! # 启用容器感知功能
//! container_aware = true
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// 系统级配置文件路径
const SYSTEM_CONFIG_PATH: &str = "/etc/rprocps.conf";

/// 用户级配置文件路径 (相对于 HOME)
const USER_CONFIG_FILE: &str = ".rprocpsrc";

/// 配置项
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// 配置项映射
    items: HashMap<String, String>,
}

impl Config {
    /// 创建空配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 从默认位置加载配置
    ///
    /// 加载顺序:
    /// 1. 系统级配置 (/etc/rprocps.conf)
    /// 2. 用户级配置 (~/.rprocpsrc) - 会覆盖系统级配置
    pub fn load() -> Self {
        let mut config = Self::new();

        // 加载系统级配置
        if let Ok(system_config) = Self::load_from_path(SYSTEM_CONFIG_PATH) {
            config.merge(system_config);
        }

        // 加载用户级配置
        if let Some(home) = std::env::var_os("HOME") {
            let user_config_path = PathBuf::from(home).join(USER_CONFIG_FILE);
            if let Ok(user_config) = Self::load_from_path(user_config_path.to_str().unwrap()) {
                config.merge(user_config);
            }
        }

        config
    }

    /// 从指定路径加载配置文件
    pub fn load_from_path(path: &str) -> Result<Self, std::io::Error> {
        let content = fs::read_to_string(path)?;
        Ok(Self::parse(&content))
    }

    /// 解析配置文件内容
    fn parse(content: &str) -> Self {
        let mut config = Self::new();

        for line in content.lines() {
            let line = line.trim();

            // 跳过空行和注释
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // 解析 key=value 格式
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim().to_string();
                let value = value.trim().to_string();
                config.items.insert(key, value);
            }
        }

        config
    }

    /// 合并另一个配置 (覆盖已有的配置项)
    fn merge(&mut self, other: Self) {
        for (key, value) in other.items {
            self.items.insert(key, value);
        }
    }

    /// 获取配置项的值
    pub fn get(&self, key: &str) -> Option<&str> {
        self.items.get(key).map(|s| s.as_str())
    }

    /// 获取布尔值配置项
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|v| {
            match v.to_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(true),
                "false" | "0" | "no" | "off" => Some(false),
                _ => None,
            }
        })
    }

    /// 检查是否启用容器感知功能
    pub fn is_container_aware_enabled(&self) -> bool {
        self.get_bool("container_aware").unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty() {
        let config = Config::parse("");
        assert!(config.items.is_empty());
    }

    #[test]
    fn test_parse_comments() {
        let content = "# This is a comment\n# Another comment\n";
        let config = Config::parse(content);
        assert!(config.items.is_empty());
    }

    #[test]
    fn test_parse_key_value() {
        let content = "container_aware = true\n";
        let config = Config::parse(content);
        assert_eq!(config.get("container_aware"), Some("true"));
    }

    #[test]
    fn test_parse_multiple_items() {
        let content = "container_aware = true\nother_option = false\n";
        let config = Config::parse(content);
        assert_eq!(config.get("container_aware"), Some("true"));
        assert_eq!(config.get("other_option"), Some("false"));
    }

    #[test]
    fn test_parse_with_spaces() {
        let content = "  container_aware  =  true  \n";
        let config = Config::parse(content);
        assert_eq!(config.get("container_aware"), Some("true"));
    }

    #[test]
    fn test_parse_mixed_content() {
        let content = r#"
# Configuration file
container_aware = true

# Another option
other_option = false
"#;
        let config = Config::parse(content);
        assert_eq!(config.get("container_aware"), Some("true"));
        assert_eq!(config.get("other_option"), Some("false"));
    }

    #[test]
    fn test_get_bool_true_variants() {
        let content = "opt1 = true\nopt2 = 1\nopt3 = yes\nopt4 = on\n";
        let config = Config::parse(content);
        assert_eq!(config.get_bool("opt1"), Some(true));
        assert_eq!(config.get_bool("opt2"), Some(true));
        assert_eq!(config.get_bool("opt3"), Some(true));
        assert_eq!(config.get_bool("opt4"), Some(true));
    }

    #[test]
    fn test_get_bool_false_variants() {
        let content = "opt1 = false\nopt2 = 0\nopt3 = no\nopt4 = off\n";
        let config = Config::parse(content);
        assert_eq!(config.get_bool("opt1"), Some(false));
        assert_eq!(config.get_bool("opt2"), Some(false));
        assert_eq!(config.get_bool("opt3"), Some(false));
        assert_eq!(config.get_bool("opt4"), Some(false));
    }

    #[test]
    fn test_get_bool_invalid() {
        let content = "opt = invalid\n";
        let config = Config::parse(content);
        assert_eq!(config.get_bool("opt"), None);
    }

    #[test]
    fn test_is_container_aware_enabled() {
        let content = "container_aware = true\n";
        let config = Config::parse(content);
        assert!(config.is_container_aware_enabled());
    }

    #[test]
    fn test_is_container_aware_disabled() {
        let content = "container_aware = false\n";
        let config = Config::parse(content);
        assert!(!config.is_container_aware_enabled());
    }

    #[test]
    fn test_is_container_aware_default() {
        let config = Config::parse("");
        assert!(!config.is_container_aware_enabled());
    }

    #[test]
    fn test_merge() {
        let mut config1 = Config::parse("opt1 = value1\nopt2 = value2\n");
        let config2 = Config::parse("opt2 = new_value2\nopt3 = value3\n");
        
        config1.merge(config2);
        
        assert_eq!(config1.get("opt1"), Some("value1"));
        assert_eq!(config1.get("opt2"), Some("new_value2")); // 被覆盖
        assert_eq!(config1.get("opt3"), Some("value3"));
    }
}
