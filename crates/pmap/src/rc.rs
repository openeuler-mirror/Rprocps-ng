//! RC 文件处理模块
//!
//! 本模块负责读取和创建 pmap 的配置文件（RC 文件）。
//! RC 文件默认位于 ~/.pmaprc

use crate::error::{PmapError, Result};
use crate::types::{Config, DisplayFormat};
use std::fs;
use std::path::PathBuf;

/// RC 文件管理器
///
/// 负责处理配置文件的读取和创建。
pub struct RcManager;

impl RcManager {
    /// 获取默认 RC 文件路径
    ///
    /// 返回 ~/.pmaprc 的完整路径。
    ///
    /// # 返回值
    ///
    /// 默认 RC 文件的路径，如果无法确定 HOME 目录则返回 None。
    ///
    /// # 示例
    ///
    /// ```
    /// use pmap::rc::RcManager;
    ///
    /// if let Some(path) = RcManager::default_rc_path() {
    ///     println!("Default RC path: {:?}", path);
    /// }
    /// ```
    pub fn default_rc_path() -> Option<PathBuf> {
        std::env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join(".pmaprc"))
    }

    /// 读取默认 RC 文件
    ///
    /// 从 ~/.pmaprc 读取配置。
    ///
    /// # 返回值
    ///
    /// 成功时返回解析后的配置，失败时返回 PmapError。
    ///
    /// # 错误
    ///
    /// - `PmapError::Io`: 无法确定 HOME 目录或文件不存在
    /// - `PmapError::Parse`: 配置格式无效
    pub fn read_default() -> Result<Config> {
        let path = Self::default_rc_path().ok_or_else(|| {
            PmapError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Cannot determine HOME directory",
            ))
        })?;

        Self::read_from(path.to_str().unwrap_or("~/.pmaprc"))
    }

    /// 从指定文件读取 RC 配置
    ///
    /// # 参数
    ///
    /// - `path`: RC 文件路径
    ///
    /// # 返回值
    ///
    /// 成功时返回解析后的配置，失败时返回 PmapError。
    ///
    /// # 错误
    ///
    /// - `PmapError::Io`: 文件不存在或无法读取
    /// - `PmapError::Parse`: 配置格式无效
    pub fn read_from(path: &str) -> Result<Config> {
        let content = fs::read_to_string(path).map_err(|e| {
            PmapError::Io(std::io::Error::new(
                e.kind(),
                format!("Failed to read RC file '{}': {}", path, e),
            ))
        })?;

        Self::parse_rc_content(&content)
    }

    /// 创建默认 RC 文件
    ///
    /// 在 ~/.pmaprc 创建新的配置文件。
    ///
    /// # 返回值
    ///
    /// 成功时返回 Ok(())，失败时返回 PmapError。
    ///
    /// # 错误
    ///
    /// - `PmapError::Io`: 无法确定 HOME 目录或无法写入文件
    pub fn create_default() -> Result<()> {
        let path = Self::default_rc_path().ok_or_else(|| {
            PmapError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Cannot determine HOME directory",
            ))
        })?;

        Self::create_to(path.to_str().unwrap_or("~/.pmaprc"))
    }

    /// 创建 RC 文件到指定路径
    ///
    /// # 参数
    ///
    /// - `path`: 目标文件路径
    ///
    /// # 返回值
    ///
    /// 成功时返回 Ok(())，失败时返回 PmapError。
    ///
    /// # 错误
    ///
    /// - `PmapError::Io`: 无法写入文件
    pub fn create_to(path: &str) -> Result<()> {
        let config = Config::default();
        let content = Self::generate_rc_content(&config);

        fs::write(path, content).map_err(|e| {
            PmapError::Io(std::io::Error::new(
                e.kind(),
                format!("Failed to write RC file '{}': {}", path, e),
            ))
        })?;

        Ok(())
    }

    /// 解析 RC 文件内容
    ///
    /// # 参数
    ///
    /// - `content`: RC 文件的文本内容
    ///
    /// # 返回值
    ///
    /// 成功时返回解析后的配置，失败时返回 PmapError::Parse。
    ///
    /// # RC 文件格式
    ///
    /// ```text
    /// # pmap configuration file
    /// format = extended
    /// show_path = true
    /// quiet = false
    /// ```
    pub fn parse_rc_content(content: &str) -> Result<Config> {
        let mut config = Config::default();

        for (line_num, line) in content.lines().enumerate() {
            let line = line.trim();

            // 跳过空行和注释
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // 解析 key = value 格式
            let parts: Vec<&str> = line.splitn(2, '=').collect();
            if parts.len() != 2 {
                return Err(PmapError::Parse(format!(
                    "Invalid format at line {}: '{}'",
                    line_num + 1,
                    line
                )));
            }

            let key = parts[0].trim();
            let value = parts[1].trim();

            match key {
                "format" => {
                    config.format = Self::parse_format(value).ok_or_else(|| {
                        PmapError::Parse(format!(
                            "Invalid format value at line {}: '{}'",
                            line_num + 1,
                            value
                        ))
                    })?;
                }
                "show_path" => {
                    config.show_path = Self::parse_bool(value).ok_or_else(|| {
                        PmapError::Parse(format!(
                            "Invalid boolean value at line {}: '{}'",
                            line_num + 1,
                            value
                        ))
                    })?;
                }
                "quiet" => {
                    config.quiet = Self::parse_bool(value).ok_or_else(|| {
                        PmapError::Parse(format!(
                            "Invalid boolean value at line {}: '{}'",
                            line_num + 1,
                            value
                        ))
                    })?;
                }
                _ => {
                    return Err(PmapError::Parse(format!(
                        "Unknown configuration key at line {}: '{}'",
                        line_num + 1,
                        key
                    )));
                }
            }
        }

        Ok(config)
    }

    /// 生成 RC 文件内容
    ///
    /// # 参数
    ///
    /// - `config`: 要保存的配置
    ///
    /// # 返回值
    ///
    /// RC 文件的文本内容
    pub fn generate_rc_content(config: &Config) -> String {
        let mut content = String::new();

        content.push_str("# pmap configuration file\n");
        content.push_str("# Generated by pmap\n");
        content.push('\n');

        // 格式
        let format_str = match config.format {
            DisplayFormat::Default => "default",
            DisplayFormat::Extended => "extended",
            DisplayFormat::Detailed => "detailed",
            DisplayFormat::Everything => "everything",
            DisplayFormat::Device => "device",
        };
        content.push_str(&format!("format = {}\n", format_str));

        // 显示路径
        content.push_str(&format!("show_path = {}\n", config.show_path));

        // 安静模式
        content.push_str(&format!("quiet = {}\n", config.quiet));

        content
    }

    /// 解析格式字符串
    fn parse_format(s: &str) -> Option<DisplayFormat> {
        match s.to_lowercase().as_str() {
            "default" => Some(DisplayFormat::Default),
            "extended" => Some(DisplayFormat::Extended),
            "detailed" => Some(DisplayFormat::Detailed),
            "everything" => Some(DisplayFormat::Everything),
            "device" => Some(DisplayFormat::Device),
            _ => None,
        }
    }

    /// 解析布尔值字符串
    fn parse_bool(s: &str) -> Option<bool> {
        match s.to_lowercase().as_str() {
            "true" | "yes" | "1" | "on" => Some(true),
            "false" | "no" | "0" | "off" => Some(false),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_rc_path() {
        // 这个测试依赖于环境变量，所以我们只验证它返回一个值
        if let Some(path) = RcManager::default_rc_path() {
            assert!(path.to_string_lossy().ends_with(".pmaprc"));
        }
    }

    #[test]
    fn test_parse_format() {
        assert_eq!(
            RcManager::parse_format("default"),
            Some(DisplayFormat::Default)
        );
        assert_eq!(
            RcManager::parse_format("extended"),
            Some(DisplayFormat::Extended)
        );
        assert_eq!(
            RcManager::parse_format("detailed"),
            Some(DisplayFormat::Detailed)
        );
        assert_eq!(
            RcManager::parse_format("everything"),
            Some(DisplayFormat::Everything)
        );
        assert_eq!(
            RcManager::parse_format("device"),
            Some(DisplayFormat::Device)
        );
        assert_eq!(
            RcManager::parse_format("DEFAULT"),
            Some(DisplayFormat::Default)
        );
        assert_eq!(RcManager::parse_format("invalid"), None);
    }

    #[test]
    fn test_parse_bool() {
        assert_eq!(RcManager::parse_bool("true"), Some(true));
        assert_eq!(RcManager::parse_bool("yes"), Some(true));
        assert_eq!(RcManager::parse_bool("1"), Some(true));
        assert_eq!(RcManager::parse_bool("on"), Some(true));
        assert_eq!(RcManager::parse_bool("TRUE"), Some(true));

        assert_eq!(RcManager::parse_bool("false"), Some(false));
        assert_eq!(RcManager::parse_bool("no"), Some(false));
        assert_eq!(RcManager::parse_bool("0"), Some(false));
        assert_eq!(RcManager::parse_bool("off"), Some(false));
        assert_eq!(RcManager::parse_bool("FALSE"), Some(false));

        assert_eq!(RcManager::parse_bool("invalid"), None);
    }

    #[test]
    fn test_parse_rc_content_valid() {
        let content = r#"
# pmap configuration file
format = extended
show_path = true
quiet = false
"#;

        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
        assert!(!config.quiet);
    }

    #[test]
    fn test_parse_rc_content_default_format() {
        let content = "format = default\n";
        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Default);
    }

    #[test]
    fn test_parse_rc_content_all_formats() {
        let formats = vec![
            ("default", DisplayFormat::Default),
            ("extended", DisplayFormat::Extended),
            ("detailed", DisplayFormat::Detailed),
            ("everything", DisplayFormat::Everything),
            ("device", DisplayFormat::Device),
        ];

        for (format_str, expected) in formats {
            let content = format!("format = {}\n", format_str);
            let config = RcManager::parse_rc_content(&content).unwrap();
            assert_eq!(config.format, expected);
        }
    }

    #[test]
    fn test_parse_rc_content_with_comments() {
        let content = r#"
# This is a comment
format = extended
# Another comment
show_path = true
# Final comment
quiet = false
"#;

        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
        assert!(!config.quiet);
    }

    #[test]
    fn test_parse_rc_content_empty_lines() {
        let content = r#"
format = extended

show_path = true

quiet = false

"#;

        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
        assert!(!config.quiet);
    }

    #[test]
    fn test_parse_rc_content_whitespace() {
        let content = "  format  =  extended  \n  show_path  =  true  \n";
        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
    }

    #[test]
    fn test_parse_rc_content_invalid_format() {
        let content = "format = invalid\n";
        let result = RcManager::parse_rc_content(content);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_parse_error());
        assert!(err.to_string().contains("Invalid format value"));
    }

    #[test]
    fn test_parse_rc_content_invalid_bool() {
        let content = "show_path = maybe\n";
        let result = RcManager::parse_rc_content(content);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_parse_error());
        assert!(err.to_string().contains("Invalid boolean value"));
    }

    #[test]
    fn test_parse_rc_content_unknown_key() {
        let content = "unknown_key = value\n";
        let result = RcManager::parse_rc_content(content);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_parse_error());
        assert!(err.to_string().contains("Unknown configuration key"));
    }

    #[test]
    fn test_parse_rc_content_invalid_line() {
        let content = "invalid line without equals\n";
        let result = RcManager::parse_rc_content(content);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_parse_error());
        assert!(err.to_string().contains("Invalid format"));
    }

    #[test]
    fn test_generate_rc_content_default() {
        let config = Config::default();
        let content = RcManager::generate_rc_content(&config);

        assert!(content.contains("# pmap configuration file"));
        assert!(content.contains("format = default"));
        assert!(content.contains("show_path = false"));
        assert!(content.contains("quiet = false"));
    }

    #[test]
    fn test_generate_rc_content_extended() {
        let config = Config::default()
            .with_format(DisplayFormat::Extended)
            .with_show_path(true)
            .with_quiet(true);

        let content = RcManager::generate_rc_content(&config);

        assert!(content.contains("format = extended"));
        assert!(content.contains("show_path = true"));
        assert!(content.contains("quiet = true"));
    }

    #[test]
    fn test_generate_rc_content_all_formats() {
        let formats = vec![
            (DisplayFormat::Default, "default"),
            (DisplayFormat::Extended, "extended"),
            (DisplayFormat::Detailed, "detailed"),
            (DisplayFormat::Everything, "everything"),
            (DisplayFormat::Device, "device"),
        ];

        for (format, expected_str) in formats {
            let config = Config::default().with_format(format);
            let content = RcManager::generate_rc_content(&config);
            assert!(content.contains(&format!("format = {}", expected_str)));
        }
    }

    #[test]
    fn test_roundtrip_parse_generate() {
        // 测试生成和解析的往返转换
        let original = Config::default()
            .with_format(DisplayFormat::Extended)
            .with_show_path(true)
            .with_quiet(false);

        let content = RcManager::generate_rc_content(&original);
        let parsed = RcManager::parse_rc_content(&content).unwrap();

        assert_eq!(parsed.format, original.format);
        assert_eq!(parsed.show_path, original.show_path);
        assert_eq!(parsed.quiet, original.quiet);
    }

    #[test]
    fn test_parse_rc_content_partial() {
        // 只设置部分选项，其他使用默认值
        let content = "format = extended\n";
        let config = RcManager::parse_rc_content(content).unwrap();

        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(!config.show_path); // 默认值
        assert!(!config.quiet); // 默认值
    }

    // ==================== 错误类型测试 ====================

    #[test]
    fn test_read_from_nonexistent_file() {
        let result = RcManager::read_from("/nonexistent/path/to/file.pmaprc");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_io_error());
    }

    #[test]
    fn test_error_exit_codes() {
        // 测试解析错误的退出码
        let content = "invalid line\n";
        let result = RcManager::parse_rc_content(content);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.exit_code(), 1);
    }
}
