//! 排序规格解析：解析 `k`/`--sort` 键串为规格列表
//!
//! 职责：
//! - 解析逗号分隔的多键，支持 `+/-` 前缀控制升降序
//! - 统一键名小写，返回 `(name, asc)` 组成的优先级序列
//!
//! 兼容性：输入语法与键名约定保持与 procps-ng 一致。
pub fn parse_sort_specs(keys: &[String]) -> Vec<(String, bool)> {
    let mut specs: Vec<(String, bool)> = Vec::new();
    for k in keys {
        for part in k.split(',') {
            if part.is_empty() {
                continue;
            }
            let (asc, name) = if let Some(rest) = part.strip_prefix('+') {
                (true, rest.to_string())
            } else if let Some(rest) = part.strip_prefix('-') {
                (false, rest.to_string())
            } else {
                (true, part.to_string())
            };
            specs.push((name.to_lowercase(), asc));
        }
    }
    specs
}
