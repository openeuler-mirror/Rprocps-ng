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
use crate::types::{Config, DisplayFormat};
use std::fs;
use std::path::PathBuf;

/// RC 文件管理器
///
/// 负责处理配置文件的读取和创建。
pub struct RcManager;

/// RC 文件中可配置的字段
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcField {
    Perm,
    Offset,
    Device,
    Inode,
    Size,
    Rss,
    Pss,
    SharedClean,
    SharedDirty,
    PrivateClean,
    PrivateDirty,
    Referenced,
    Anonymous,
    AnonHugePages,
    Swap,
    KernelPageSize,
    MmuPageSize,
    Locked,
    VmFlags,
    Mapping,
}

impl RcField {
    /// 从字符串解析字段名
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "Perm" => Some(Self::Perm),
            "Offset" => Some(Self::Offset),
            "Device" => Some(Self::Device),
            "Inode" => Some(Self::Inode),
            "Size" => Some(Self::Size),
            "Rss" => Some(Self::Rss),
            "Pss" => Some(Self::Pss),
            "Shared_Clean" => Some(Self::SharedClean),
            "Shared_Dirty" => Some(Self::SharedDirty),
            "Private_Clean" => Some(Self::PrivateClean),
            "Private_Dirty" => Some(Self::PrivateDirty),
            "Referenced" => Some(Self::Referenced),
            "Anonymous" => Some(Self::Anonymous),
            "AnonHugePages" => Some(Self::AnonHugePages),
            "Swap" => Some(Self::Swap),
            "KernelPageSize" => Some(Self::KernelPageSize),
            "MMUPageSize" => Some(Self::MmuPageSize),
            "Locked" => Some(Self::Locked),
            "VmFlags" => Some(Self::VmFlags),
            "Mapping" => Some(Self::Mapping),
            _ => None,
        }
    }

    /// 转换为字符串
    fn as_str(&self) -> &'static str {
        match self {
            Self::Perm => "Perm",
            Self::Offset => "Offset",
            Self::Device => "Device",
            Self::Inode => "Inode",
            Self::Size => "Size",
            Self::Rss => "Rss",
            Self::Pss => "Pss",
            Self::SharedClean => "Shared_Clean",
            Self::SharedDirty => "Shared_Dirty",
            Self::PrivateClean => "Private_Clean",
            Self::PrivateDirty => "Private_Dirty",
            Self::Referenced => "Referenced",
            Self::Anonymous => "Anonymous",
            Self::AnonHugePages => "AnonHugePages",
            Self::Swap => "Swap",
            Self::KernelPageSize => "KernelPageSize",
            Self::MmuPageSize => "MMUPageSize",
            Self::Locked => "Locked",
            Self::VmFlags => "VmFlags",
            Self::Mapping => "Mapping",
        }
    }
}

/// RC 文件配置
#[derive(Debug, Clone, Default)]
pub struct RcConfig {
    /// 启用的字段列表
    pub enabled_fields: Vec<RcField>,
    /// 是否显示路径
    pub show_path: bool,
}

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
    /// 从 ~/.pmaprc 读取配置。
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
    pub fn parse_rc_content(content: &str) -> Result<Config> {
        let mut config = Config::default();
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
                    if let Some(field) = RcField::from_str(line) {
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

        // 根据启用的字段确定显示格式
        config.format = Self::determine_format_from_fields(&rc_config.enabled_fields);
        config.show_path = rc_config.show_path;

        Ok(config)
    }

    /// 根据启用的字段确定显示格式
    fn determine_format_from_fields(fields: &[RcField]) -> DisplayFormat {
        if fields.is_empty() {
            return DisplayFormat::Default;
        }

        // 检查是否包含扩展格式的字段
        let has_extended_fields = fields.iter().any(|f| {
            matches!(
                f,
                RcField::Rss
                    | RcField::Pss
                    | RcField::SharedClean
                    | RcField::SharedDirty
                    | RcField::PrivateClean
                    | RcField::PrivateDirty
            )
        });

        // 检查是否包含设备格式的字段
        let has_device_fields = fields
            .iter()
            .any(|f| matches!(f, RcField::Device | RcField::Inode | RcField::Offset));

        if has_extended_fields {
            DisplayFormat::Extended
        } else if has_device_fields {
            DisplayFormat::Device
        } else {
            DisplayFormat::Default
        }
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
        assert_eq!(RcField::from_str("Perm"), Some(RcField::Perm));
        assert_eq!(RcField::from_str("Rss"), Some(RcField::Rss));
        assert_eq!(RcField::from_str("Shared_Clean"), Some(RcField::SharedClean));
        assert_eq!(RcField::from_str("MMUPageSize"), Some(RcField::MmuPageSize));
        assert_eq!(RcField::from_str("Unknown"), None);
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
        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Default);
        assert!(!config.show_path);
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
        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
    }

    #[test]
    fn test_parse_rc_content_device_format() {
        let content = r#"
[Fields Display]
Device
Inode
Offset
"#;
        let config = RcManager::parse_rc_content(content).unwrap();
        assert_eq!(config.format, DisplayFormat::Device);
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
        let config = RcManager::parse_rc_content(content).unwrap();
        // 只有 Pss 被启用
        assert_eq!(config.format, DisplayFormat::Extended);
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
