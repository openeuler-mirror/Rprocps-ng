//! 应用错误类型

use crate::cli::{ParseError, ValidationError};
use crate::config::ConfigError;
use crate::collector::CollectionError;
use crate::renderer::RenderError;

/// PS 应用错误
#[derive(Debug)]
pub enum PsError {
    // CLI 层错误
    ParseError(ParseError),
    ValidationError(ValidationError),
    
    // 应用层错误
    ConfigError(ConfigError),
    
    // 基础设施层错误
    CollectionError(CollectionError),
    RenderError(RenderError),
    
    // 系统错误
    IoError(std::io::Error),
    
    // 其他错误
    Other(String),
}

impl std::fmt::Display for PsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PsError::ParseError(e) => write!(f, "Parse error: {}", e),
            PsError::ValidationError(e) => write!(f, "Validation error: {}", e),
            PsError::ConfigError(e) => write!(f, "Config error: {}", e),
            PsError::CollectionError(e) => write!(f, "Collection error: {}", e),
            PsError::RenderError(e) => write!(f, "Render error: {}", e),
            PsError::IoError(e) => write!(f, "IO error: {}", e),
            PsError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for PsError {}

impl From<ParseError> for PsError {
    fn from(e: ParseError) -> Self {
        PsError::ParseError(e)
    }
}

impl From<ValidationError> for PsError {
    fn from(e: ValidationError) -> Self {
        PsError::ValidationError(e)
    }
}

impl From<ConfigError> for PsError {
    fn from(e: ConfigError) -> Self {
        PsError::ConfigError(e)
    }
}

impl From<CollectionError> for PsError {
    fn from(e: CollectionError) -> Self {
        PsError::CollectionError(e)
    }
}

impl From<RenderError> for PsError {
    fn from(e: RenderError) -> Self {
        PsError::RenderError(e)
    }
}

impl From<std::io::Error> for PsError {
    fn from(e: std::io::Error) -> Self {
        PsError::IoError(e)
    }
}