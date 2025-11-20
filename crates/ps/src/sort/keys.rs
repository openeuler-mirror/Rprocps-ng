/// 解析排序键：
/// - 支持逗号分隔的多个键
/// - 支持前缀 `+`（升序，默认）与 `-`（降序）
/// - 统一键名小写，返回 `(name, asc)` 列表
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
