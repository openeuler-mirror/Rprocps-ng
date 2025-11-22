//! Renderer 层：输出渲染

pub mod table;

pub use table::TableRenderer;

use crate::domain::formatter::FormattedRow;

/// 渲染错误
#[derive(Debug)]
pub enum RenderError {
    IoError(std::io::Error),
    FormatError(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::IoError(e) => write!(f, "IO error: {}", e),
            RenderError::FormatError(msg) => write!(f, "Format error: {}", msg),
        }
    }
}

impl std::error::Error for RenderError {}

impl From<std::io::Error> for RenderError {
    fn from(e: std::io::Error) -> Self {
        RenderError::IoError(e)
    }
}