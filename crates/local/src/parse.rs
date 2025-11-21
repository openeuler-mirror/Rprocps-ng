//! 解析与安全转换（对应上游 `strutils.*` 的现代化替代）

pub fn i64_or_err(s: &str, ctx: &str) -> Result<i64, String> {
    s.parse::<i64>()
        .map_err(|e| format!("Failed to parse '{}' as i64 in {}: {}", s, ctx, e))
}

pub fn f64_or_err(s: &str, ctx: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|e| format!("Failed to parse '{}' as f64 in {}: {}", s, ctx, e))
}
