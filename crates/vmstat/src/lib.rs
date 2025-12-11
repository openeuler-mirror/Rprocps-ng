//! vmstat - Virtual Memory Statistics
//!
//! A Rust implementation of the vmstat command for reporting virtual memory statistics.

pub mod cli;
pub mod collector;
pub mod config;
pub mod error;
pub mod formatter;
pub mod runner;
pub mod types;

pub use error::VmstatError;
pub use runner::Runner;

/// Result type for vmstat operations
pub type Result<T> = std::result::Result<T, VmstatError>;