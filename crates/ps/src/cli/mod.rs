//! CLI 层：命令行参数解析和验证

pub mod args;
pub mod parser;
pub mod validator;
pub mod help;

pub use args::{ParsedArgs, RawArgs, SelectionArgs, FormatArgs, SortArgs, OutputArgs, SpecialCommand, ThreadsFormat, BsdFlags, SortKey};
pub use parser::parse;
pub use validator::validate;
pub use help::{print_help, print_version, print_format_specifiers};

use std::fmt;

/// CLI 解析错误
#[derive(Debug)]
pub enum ParseError {
    InvalidArgument(String),
    MissingValue(String),
    ConflictingOptions(String, String),
    UnknownOption(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidArgument(msg) => write!(f, "Invalid argument: {}", msg),
            ParseError::MissingValue(opt) => write!(f, "Missing value for option: {}", opt),
            ParseError::ConflictingOptions(a, b) => write!(f, "Conflicting options: {} and {}", a, b),
            ParseError::UnknownOption(opt) => write!(f, "Unknown option: {}", opt),
        }
    }
}

impl std::error::Error for ParseError {}

/// CLI 验证错误
#[derive(Debug)]
pub enum ValidationError {
    OptionConflict(String),
    InvalidCombination(String),
    InvalidValue(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::OptionConflict(msg) => write!(f, "Option conflict: {}", msg),
            ValidationError::InvalidCombination(msg) => write!(f, "Invalid combination: {}", msg),
            ValidationError::InvalidValue(msg) => write!(f, "Invalid value: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}