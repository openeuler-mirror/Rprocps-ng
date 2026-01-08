//! RC 文件处理模块
//!
//! 本模块负责读取和创建 pmap 的配置文件（RC 文件）。
//! RC 文件默认位于 ~/.pmaprc
//!
//! RC 文件格式（与原生 pmap 兼容）：
//! ```text
//! # pmap's Config File
//!
//! # All the entries are case sensitive.
//! # Unsupported entries are ignored!
//!
//! [Fields Display]
//!
//! # To enable a field uncomment its entry
//!
//! #Perm
//! #Offset
//! ...
//!
//! [Mapping]
//!
//! # to show paths in the mapping column uncomment the following line
//! #ShowPath
//! ```

use crate::error::{PmapError, Result};
use crate::types::{RcConfig, RcField};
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
    pub fn default_rc_path() -> Option<PathBuf> {
        std::env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join(".pmaprc"))
    }

    /// 读取默认 RC 文件
    ///
    /// 从 ~/.pmaprc 读取配置，返回 RcConfig。
    pub fn read_default() -> Result<RcConfig> {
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
    /// 返回 RcConfig，包含启用的字段列表（按顺序）和 show_path 选项。
    pub fn read_from(path: &str) -> Result<RcConfig> {
        let content = fs::read_to_string(path).map_err(|e| {
            PmapError::Io(std::io::Error::new(
                e.kind(),
                format!("Failed to read RC file '{}': {}", path, e),
            ))
        })?;

        Self::parse_rc_content(&content)
    }

    /// 创建默认 RC 文件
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
    pub fn create_to(path: &str) -> Result<()> {
        let content = Self::generate_rc_content();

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
    /// 原生 pmap 的 RC 文件格式是 INI 风格的配置文件。
    /// 返回 RcConfig，包含启用的字段列表（按顺序）和 show_path 选项。
    ///
    /// # 参数
    ///
    /// - `content`: RC 文件的内容字符串
    ///
    /// # 返回值
    ///
    /// 成功返回 RcConfig，包含：
    /// - `enabled_fields`: 启用的字段列表，按在 RC 文件中出现的顺序排列
    /// - `show_path`: 是否显示完整路径
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::rc::RcManager;
    ///
    /// let content = r#"
    /// [Fields Display]
    /// Rss
    /// Pss
    /// Size
    ///
    /// [Mapping]
    /// ShowPath
    /// "#;
    ///
    /// let rc_config = RcManager::parse_rc_content(content).unwrap();
    /// assert_eq!(rc_config.enabled_fields.len(), 3);
    /// assert!(rc_config.show_path);
    /// ```
    pub fn parse_rc_content(content: &str) -> Result<RcConfig> {
        let mut rc_config = RcConfig::default();
        let mut current_section = String::new();

        for line in content.lines() {
            let line = line.trim();

            // 跳过空行和注释
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // 检查是否是节标题
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_string();
                continue;
            }

            // 根据当前节解析内容
            match current_section.as_str() {
                "Fields Display" => {
                    // 字段名（未注释的行表示启用该字段）
                    // 未知字段会被静默忽略（RcField::parse 返回 None）
                    if let Some(field) = RcField::parse(line) {
                        rc_config.enabled_fields.push(field);
                    }
                }
                "Mapping" => {
                    // ShowPath 选项
                    if line == "ShowPath" {
                        rc_config.show_path = true;
                    }
                }
                _ => {
                    // 忽略未知节
                }
            }
        }

        Ok(rc_config)
    }

    /// 生成 RC 文件内容
    ///
    /// 生成与原生 pmap 兼容的 RC 文件格式。
    pub fn generate_rc_content() -> String {
        let mut content = String::new();

        content.push_str("# pmap's Config File\n");
        content.push('\n');
        content.push_str("# All the entries are case sensitive.\n");
        content.push_str("# Unsupported entries are ignored!\n");
        content.push('\n');
        content.push_str("[Fields Display]\n");
        content.push('\n');
        content.push_str("# To enable a field uncomment its entry\n");
        content.push('\n');

        // 所有可用字段（默认注释掉）
        let fields = [
            RcField::Perm,
            RcField::Offset,
            RcField::Device,
            RcField::Inode,
            RcField::Size,
            RcField::Rss,
            RcField::Pss,
            RcField::SharedClean,
            RcField::SharedDirty,
            RcField::PrivateClean,
            RcField::PrivateDirty,
            RcField::Referenced,
            RcField::Anonymous,
            RcField::AnonHugePages,
            RcField::Swap,
            RcField::KernelPageSize,
            RcField::MmuPageSize,
            RcField::Locked,
            RcField::VmFlags,
            RcField::Mapping,
        ];

        for field in &fields {
            content.push_str(&format!("#{}\n", field.as_str()));
        }

        content.push('\n');
        content.push('\n');
        content.push_str("[Mapping]\n");
        content.push('\n');
        content.push_str("# to show paths in the mapping column uncomment the following line\n");
        content.push_str("#ShowPath\n");
        content.push('\n');
        content.push('\n');

        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_rc_path() {
        if let Some(path) = RcManager::default_rc_path() {
            assert!(path.to_string_lossy().ends_with(".pmaprc"));
        }
    }

    #[test]
    fn test_rc_field_from_str() {
        assert_eq!(RcField::parse("Perm"), Some(RcField::Perm));
        assert_eq!(RcField::parse("Rss"), Some(RcField::Rss));
        assert_eq!(RcField::parse("Shared_Clean"), Some(RcField::SharedClean));
        assert_eq!(RcField::parse("MMUPageSize"), Some(RcField::MmuPageSize));
        assert_eq!(RcField::parse("Unknown"), None);
    }

    #[test]
    fn test_rc_field_as_str() {
        assert_eq!(RcField::Perm.as_str(), "Perm");
        assert_eq!(RcField::SharedClean.as_str(), "Shared_Clean");
        assert_eq!(RcField::MmuPageSize.as_str(), "MMUPageSize");
    }

    #[test]
    fn test_parse_rc_content_empty() {
        let content = "";
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert!(rc_config.enabled_fields.is_empty());
        assert!(!rc_config.show_path);
    }

    #[test]
    fn test_parse_rc_content_with_fields() {
        let content = r#"
[Fields Display]
Rss
Pss

[Mapping]
ShowPath
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 2);
        assert_eq!(rc_config.enabled_fields[0], RcField::Rss);
        assert_eq!(rc_config.enabled_fields[1], RcField::Pss);
        assert!(rc_config.show_path);
    }

    #[test]
    fn test_parse_rc_content_device_fields() {
        let content = r#"
[Fields Display]
Device
Inode
Offset
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 3);
        assert_eq!(rc_config.enabled_fields[0], RcField::Device);
        assert_eq!(rc_config.enabled_fields[1], RcField::Inode);
        assert_eq!(rc_config.enabled_fields[2], RcField::Offset);
    }

    #[test]
    fn test_parse_rc_content_with_comments() {
        let content = r#"
# This is a comment
[Fields Display]
# Another comment
#Rss
Pss
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        // 只有 Pss 被启用（#Rss 是注释）
        assert_eq!(rc_config.enabled_fields.len(), 1);
        assert_eq!(rc_config.enabled_fields[0], RcField::Pss);
    }

    #[test]
    fn test_parse_rc_content_preserves_field_order() {
        let content = r#"
[Fields Display]
Size
Rss
Pss
Mapping
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 4);
        assert_eq!(rc_config.enabled_fields[0], RcField::Size);
        assert_eq!(rc_config.enabled_fields[1], RcField::Rss);
        assert_eq!(rc_config.enabled_fields[2], RcField::Pss);
        assert_eq!(rc_config.enabled_fields[3], RcField::Mapping);
    }

    #[test]
    fn test_parse_rc_content_ignores_unknown_fields() {
        let content = r#"
[Fields Display]
Rss
UnknownField
Pss
AnotherUnknown
Size
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        // 只有已知字段被解析，未知字段被忽略
        assert_eq!(rc_config.enabled_fields.len(), 3);
        assert_eq!(rc_config.enabled_fields[0], RcField::Rss);
        assert_eq!(rc_config.enabled_fields[1], RcField::Pss);
        assert_eq!(rc_config.enabled_fields[2], RcField::Size);
    }

    #[test]
    fn test_parse_rc_content_ignores_unknown_sections() {
        let content = r#"
[Unknown Section]
SomeValue

[Fields Display]
Rss

[Another Unknown]
AnotherValue

[Mapping]
ShowPath
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 1);
        assert_eq!(rc_config.enabled_fields[0], RcField::Rss);
        assert!(rc_config.show_path);
    }

    #[test]
    fn test_parse_rc_content_all_fields() {
        let content = r#"
[Fields Display]
Perm
Offset
Device
Inode
Size
Rss
Pss
Shared_Clean
Shared_Dirty
Private_Clean
Private_Dirty
Referenced
Anonymous
AnonHugePages
Swap
KernelPageSize
MMUPageSize
Locked
VmFlags
Mapping

[Mapping]
ShowPath
"#;
        let rc_config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 20);
        assert!(rc_config.show_path);
        
        // 验证所有字段都被正确解析
        assert_eq!(rc_config.enabled_fields[0], RcField::Perm);
        assert_eq!(rc_config.enabled_fields[1], RcField::Offset);
        assert_eq!(rc_config.enabled_fields[2], RcField::Device);
        assert_eq!(rc_config.enabled_fields[3], RcField::Inode);
        assert_eq!(rc_config.enabled_fields[4], RcField::Size);
        assert_eq!(rc_config.enabled_fields[5], RcField::Rss);
        assert_eq!(rc_config.enabled_fields[6], RcField::Pss);
        assert_eq!(rc_config.enabled_fields[7], RcField::SharedClean);
        assert_eq!(rc_config.enabled_fields[8], RcField::SharedDirty);
        assert_eq!(rc_config.enabled_fields[9], RcField::PrivateClean);
        assert_eq!(rc_config.enabled_fields[10], RcField::PrivateDirty);
        assert_eq!(rc_config.enabled_fields[11], RcField::Referenced);
        assert_eq!(rc_config.enabled_fields[12], RcField::Anonymous);
        assert_eq!(rc_config.enabled_fields[13], RcField::AnonHugePages);
        assert_eq!(rc_config.enabled_fields[14], RcField::Swap);
        assert_eq!(rc_config.enabled_fields[15], RcField::KernelPageSize);
        assert_eq!(rc_config.enabled_fields[16], RcField::MmuPageSize);
        assert_eq!(rc_config.enabled_fields[17], RcField::Locked);
        assert_eq!(rc_config.enabled_fields[18], RcField::VmFlags);
        assert_eq!(rc_config.enabled_fields[19], RcField::Mapping);
    }

    #[test]
    fn test_generate_rc_content() {
        let content = RcManager::generate_rc_content();

        assert!(content.contains("# pmap's Config File"));
        assert!(content.contains("[Fields Display]"));
        assert!(content.contains("#Perm"));
        assert!(content.contains("#Rss"));
        assert!(content.contains("[Mapping]"));
        assert!(content.contains("#ShowPath"));
    }

    #[test]
    fn test_read_from_nonexistent_file() {
        let result = RcManager::read_from("/nonexistent/path/to/file.pmaprc");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_io_error());
    }
}
