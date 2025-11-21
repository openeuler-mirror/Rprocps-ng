//! 解析与安全转换（对应上游 `strutils.*` 的现代化替代）

use libproc::errors::{Error, Result};

pub fn i64_or_err(s: &str, ctx: &str) -> Result<i64> {
    match s.parse::<i64>() {
        Ok(v) => Ok(v),
        Err(e) => Err(Error::ParseField { field: ctx.to_string(), message: Some(format!("'{}' ({})", s, e)) }),
    }
}

pub fn f64_or_err(s: &str, ctx: &str) -> Result<f64> {
    match s.parse::<f64>() {
        Ok(v) => Ok(v),
        Err(e) => Err(Error::ParseField { field: ctx.to_string(), message: Some(format!("'{}' ({})", s, e)) }),
    }
}
