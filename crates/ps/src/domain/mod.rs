//! Domain 层：核心业务模型和策略

pub mod formatter;
pub mod process;
pub mod selector;
pub mod sorter;

pub use formatter::ProcessFormatter;
pub use process::{Process, ProcessState};
pub use selector::ProcessSelector;
pub use sorter::ProcessSorter;
