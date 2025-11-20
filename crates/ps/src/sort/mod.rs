//! 排序模块：解析排序规格并生成比较器
//!
//! 结构：
//! - `sort_spec`：解析排序键，支持 `+/-` 前缀与逗号分隔
//! - `comparator`：根据键生成比较器并应用到 `Row` 列表
//!
//! 接口：
//! - `apply_sort(rows, keys)`：对行列表按键排序（与上游一致）
mod comparator;
mod sort_spec;

pub use comparator::apply_sort;
