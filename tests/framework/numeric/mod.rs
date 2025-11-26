//! 数值验证模块
//! 
//! 提供数值提取、对比和验证功能

pub mod extractor;
pub mod comparator;
pub mod rules;

pub use extractor::{NumericExtractor, NumericValue, NumericType};
pub use comparator::{NumericComparator, NumericComparisonResult, ToleranceRule};
pub use rules::{free_numeric_rules, ps_numeric_rules, uptime_numeric_rules};