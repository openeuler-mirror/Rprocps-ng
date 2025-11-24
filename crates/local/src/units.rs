//! 单位换算与规模选择（对应 `units.*`）

pub enum Scale {
    Bytes,
    Kibi,
    Mebi,
    Gibi,
}

pub fn scale_bytes(bytes: u64, s: Scale) -> f64 {
    match s {
        Scale::Bytes => bytes as f64,
        Scale::Kibi => (bytes as f64) / 1024.0,
        Scale::Mebi => (bytes as f64) / (1024.0 * 1024.0),
        Scale::Gibi => (bytes as f64) / (1024.0 * 1024.0 * 1024.0),
    }
}

