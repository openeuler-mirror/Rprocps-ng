//! sysinfo::uptime 模块：系统运行时长与负载信息
//!
//! - `read_uptime()`：读取 `/proc/uptime`，返回总运行秒与空闲秒
//! - `read_container_uptime()`：容器内进程 1 的运行时长（基于 `starttime`）
//! - `read_loadavg()`：读取 `/proc/loadavg`，返回 1/5/15 分钟平均负载
//!
//! 解析与错误：I/O 使用 `IoPath`，解析细化到字段级 `ParseField { field, message }`。
use crate::errors::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct Uptime {
    pub uptime_secs: f64,
    pub idle_secs: f64,
}

pub fn read_uptime() -> Result<Uptime> {
    let path = "/proc/uptime";
    let s = std::fs::read_to_string(path).map_err(|e| Error::IoPath {
        source: e,
        path: path.to_string(),
    })?;
    parse_uptime_str(&s)
}

pub fn read_container_uptime() -> Result<f64> {
    let mut hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    if hz <= 0.0 {
        hz = 100.0;
    }
    if hz < 10.0 {
        hz = 100.0;
    }
    let p = "/proc/1/stat";
    let stat = std::fs::read_to_string(p).map_err(|e| Error::IoPath {
        source: e,
        path: p.to_string(),
    })?;
    let close = match stat.rfind(')') {
        Some(i) => i,
        None => {
            return Err(Error::ParseField {
                field: "comm_close_paren".to_string(),
                message: None,
            })
        }
    };
    let rest = stat[close + 1..].trim_start();
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if toks.len() < 20 {
        return Err(Error::ParseField {
            field: "stat.fields".to_string(),
            message: Some(format!("len={}", toks.len())),
        });
    }
    let starttime_ticks = toks[19].parse::<u64>().map_err(|e| Error::ParseField {
        field: "starttime_ticks".to_string(),
        message: Some(e.to_string()),
    })?;
    let start_secs = (starttime_ticks as f64) / hz;
    let up = read_uptime()?;
    let elapsed = up.uptime_secs - start_secs;
    if elapsed < 0.0 {
        return Ok(0.0);
    }
    Ok(elapsed)
}

#[derive(Clone, Debug, Default)]
pub struct LoadAvg {
    pub av1: f64,
    pub av5: f64,
    pub av15: f64,
}

pub fn read_loadavg() -> Result<LoadAvg> {
    let path = "/proc/loadavg";
    let s = std::fs::read_to_string(path).map_err(|e| Error::IoPath {
        source: e,
        path: path.to_string(),
    })?;
    parse_loadavg_str(&s)
}

/// 解析 `/proc/uptime` 文本为 `Uptime`
pub fn parse_uptime_str(s: &str) -> Result<Uptime> {
    let mut it = s.split_whitespace();
    let up = it.next().ok_or(Error::ParseField {
        field: "uptime_secs".to_string(),
        message: Some("missing".to_string()),
    })?;
    let id = it.next().ok_or(Error::ParseField {
        field: "idle_secs".to_string(),
        message: Some("missing".to_string()),
    })?;
    let uptime_secs = up.parse::<f64>().map_err(|e| Error::ParseField {
        field: "uptime_secs".to_string(),
        message: Some(e.to_string()),
    })?;
    let idle_secs = id.parse::<f64>().map_err(|e| Error::ParseField {
        field: "idle_secs".to_string(),
        message: Some(e.to_string()),
    })?;
    Ok(Uptime {
        uptime_secs,
        idle_secs,
    })
}

/// 解析 `/proc/loadavg` 文本为 `LoadAvg`
pub fn parse_loadavg_str(s: &str) -> Result<LoadAvg> {
    let mut it = s.split_whitespace();
    let av1 = it
        .next()
        .ok_or(Error::ParseField {
            field: "av1".to_string(),
            message: Some("missing".to_string()),
        })?
        .parse::<f64>()
        .map_err(|e| Error::ParseField {
            field: "av1".to_string(),
            message: Some(e.to_string()),
        })?;
    let av5 = it
        .next()
        .ok_or(Error::ParseField {
            field: "av5".to_string(),
            message: Some("missing".to_string()),
        })?
        .parse::<f64>()
        .map_err(|e| Error::ParseField {
            field: "av5".to_string(),
            message: Some(e.to_string()),
        })?;
    let av15 = it
        .next()
        .ok_or(Error::ParseField {
            field: "av15".to_string(),
            message: Some("missing".to_string()),
        })?
        .parse::<f64>()
        .map_err(|e| Error::ParseField {
            field: "av15".to_string(),
            message: Some(e.to_string()),
        })?;
    Ok(LoadAvg { av1, av5, av15 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uptime_str_basic() {
        let s = "123.5 456.0";
        let up = parse_uptime_str(s).unwrap();
        assert_eq!(up.uptime_secs, 123.5);
        assert_eq!(up.idle_secs, 456.0);
    }

    #[test]
    fn test_parse_loadavg_str_basic() {
        let s = "0.10 0.20 0.30 3/100 12345";
        let lv = parse_loadavg_str(s).unwrap();
        assert_eq!(lv.av1, 0.10);
        assert_eq!(lv.av5, 0.20);
        assert_eq!(lv.av15, 0.30);
    }
}
