//! 进程匹配功能
//!
//! 定义进程匹配器，用于根据选择条件匹配进程。

use crate::types::SelectCriteria;

/// 进程匹配器
pub struct ProcessMatcher {
    /// 选择条件
    #[allow(dead_code)]
    criteria: SelectCriteria,
}

impl ProcessMatcher {
    /// 创建新的进程匹配器
    pub fn new(criteria: SelectCriteria) -> Self {
        Self { criteria }
    }
}
