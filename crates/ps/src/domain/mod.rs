//! Domain 层：核心业务模型和策略

pub mod process;
pub mod selector;
pub mod sorter;
pub mod formatter;

pub use process::{Process, ProcessState};
pub use selector::ProcessSelector;
pub use sorter::ProcessSorter;
pub use formatter::ProcessFormatter;