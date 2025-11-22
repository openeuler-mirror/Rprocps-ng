//! Config 层：配置构建和管理

pub mod builder;

pub use builder::build;

use crate::domain::Process;
use std::cmp::Ordering;

/// PS 完整配置
#[derive(Debug, Clone)]
pub struct PsConfig {
    pub selection: SelectionConfig,
    pub format: FormatConfig,
    pub sort: SortConfig,
    pub output: OutputConfig,
}

/// 选择配置
#[derive(Debug, Clone)]
pub struct SelectionConfig {
    pub mode: SelectionMode,
    pub negate: bool,
}

/// 选择模式
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionMode {
    CurrentTty,
    All,
    AllWithTty,
    AllNoLeaders,
    Quick(Vec<i32>),
    Custom,
}

/// 格式配置
#[derive(Debug, Clone)]
pub struct FormatConfig {
    pub style: FormatStyle,
    pub show_threads: bool,
}

/// 格式风格
#[derive(Debug, Clone, PartialEq)]
pub enum FormatStyle {
    Default,
    BsdShort,
    BsdLong,
    SysVLong,
    User,
    Jobs,
    Custom,
}

/// 排序配置
#[derive(Debug, Clone)]
pub struct SortConfig {
    pub keys: Vec<SortSpec>,
}

#[derive(Debug, Clone)]
pub struct SortSpec {
    pub field: SortField,
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SortField {
    Pid,
    Ppid,
    Cpu,
    Memory,
    Time,
    Command,
    User,
    Custom(String),
}

/// 输出配置
#[derive(Debug, Clone)]
pub struct OutputConfig {
    pub show_header: bool,
    pub terminal_width: Option<usize>,
    pub truncate_command: bool,
}

/// 配置错误
#[derive(Debug)]
pub enum ConfigError {
    InvalidSelection(String),
    InvalidFormat(String),
    InvalidSort(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::InvalidSelection(msg) => write!(f, "Invalid selection: {}", msg),
            ConfigError::InvalidFormat(msg) => write!(f, "Invalid format: {}", msg),
            ConfigError::InvalidSort(msg) => write!(f, "Invalid sort: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}