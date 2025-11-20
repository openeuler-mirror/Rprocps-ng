//! 排序模块：解析排序键与生成比较器
//!
//! 结构：
//! - `keys`：解析排序键，支持 `+/-` 前缀与逗号分隔
//! - `cmp`：根据键生成比较器并应用到 `Row` 列表
//!
//! 接口：
//! - `apply_sort(rows, keys)`：对行列表按键排序（与上游一致）
mod cmp;
mod keys;

pub use cmp::apply_sort;
