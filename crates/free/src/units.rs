//! 单位转换模块
//!
//! 提供内存单位转换功能，支持二进制单位（KiB, MiB等）和十进制单位（KB, MB等）。

use crate::cli::Cli;

/// 单位类型
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    /// 字节
    Bytes,
    /// 千字节（1000）
    Kilo,
    /// 兆字节（1000^2）
    Mega,
    /// 吉字节（1000^3）
    Giga,
    /// 太字节（1000^4）
    Tera,
    /// 拍字节（1000^5）
    Peta,
    /// 千字节（1024）
    Kibi,
    /// 兆字节（1024^2）
    Mebi,
    /// 吉字节（1024^3）
    Gibi,
    /// 太字节（1024^4）
    Tebi,
    /// 拍字节（1024^5）
    Pebi,
}

/// 单位转换器
///
/// 负责将内存值从 KiB 转换为用户指定的单位，或转换为人类可读格式。
pub struct UnitConverter {
    /// 目标单位（None 表示默认 KiB）
    unit: Option<Unit>,
    /// 是否使用人类可读格式
    human_readable: bool,
    /// 是否使用 SI 单位（十进制）
    si: bool,
}

impl UnitConverter {
    /// 从命令行参数创建转换器
    pub fn from_cli(cli: &Cli) -> Self {
        let unit = Self::select_unit(cli);
        
        Self {
            unit,
            human_readable: cli.human_readable,
            si: cli.si,
        }
    }

    /// 根据命令行参数选择单位
    fn select_unit(cli: &Cli) -> Option<Unit> {
        // 显式指定的单位优先
        if cli.bytes {
            return Some(Unit::Bytes);
        }
        if cli.kilo {
            return Some(Unit::Kilo);
        }
        if cli.mega {
            return Some(Unit::Mega);
        }
        if cli.giga {
            return Some(Unit::Giga);
        }
        if cli.tera {
            return Some(Unit::Tera);
        }
        if cli.peta {
            return Some(Unit::Peta);
        }

        // 如果指定了 --si，将二进制单位转换为十进制单位
        if cli.si {
            if cli.kibi {
                return Some(Unit::Kilo);
            }
            if cli.mebi {
                return Some(Unit::Mega);
            }
            if cli.gibi {
                return Some(Unit::Giga);
            }
            if cli.tebi {
                return Some(Unit::Tera);
            }
            if cli.pebi {
                return Some(Unit::Peta);
            }
        }

        // 二进制单位
        if cli.kibi {
            return Some(Unit::Kibi);
        }
        if cli.mebi {
            return Some(Unit::Mebi);
        }
        if cli.gibi {
            return Some(Unit::Gibi);
        }
        if cli.tebi {
            return Some(Unit::Tebi);
        }
        if cli.pebi {
            return Some(Unit::Pebi);
        }

        // 默认：如果指定了 --si 但没有指定单位，使用 Kilo
        if cli.si {
            return Some(Unit::Kilo);
        }

        // 否则使用默认 KiB（None）
        None
    }

    /// 转换值（从 KiB）
    ///
    /// 如果启用了人类可读格式，返回带单位后缀的字符串（如 "1.5Gi"）。
    /// 否则返回转换后的数值字符串。
    pub fn convert(&self, value_kib: u64) -> String {
        if self.human_readable {
            self.humanize(value_kib)
        } else if let Some(unit) = self.unit {
            self.scale(value_kib, unit).to_string()
        } else {
            // 默认 KiB
            value_kib.to_string()
        }
    }

    /// 缩放值到指定单位
    fn scale(&self, value_kib: u64, unit: Unit) -> u64 {
        match unit {
            Unit::Bytes => value_kib.saturating_mul(1024),
            Unit::Kilo => value_kib.saturating_mul(1024) / 1000,
            Unit::Mega => value_kib.saturating_mul(1024) / 1_000_000,
            Unit::Giga => value_kib.saturating_mul(1024) / 1_000_000_000,
            Unit::Tera => value_kib.saturating_mul(1024) / 1_000_000_000_000,
            Unit::Peta => value_kib.saturating_mul(1024) / 1_000_000_000_000_000,
            Unit::Kibi => value_kib,
            Unit::Mebi => value_kib / 1024,
            Unit::Gibi => value_kib / (1024 * 1024),
            Unit::Tebi => value_kib / (1024 * 1024 * 1024),
            Unit::Pebi => value_kib / (1024_u64 * 1024 * 1024 * 1024 * 1024),
        }
    }

    /// 转换为人类可读格式
    ///
    /// 自动选择合适的单位，并格式化为易读的字符串。
    fn humanize(&self, value_kib: u64) -> String {
        if value_kib == 0 {
            return "0B".to_string();
        }

        let bytes = value_kib.saturating_mul(1024);

        if self.si {
            // SI 单位（十进制）
            self.humanize_si(bytes as f64)
        } else {
            // 二进制单位
            self.humanize_binary(bytes as f64)
        }
    }

    /// SI 单位人类可读格式
    fn humanize_si(&self, bytes: f64) -> String {
        const K: f64 = 1_000.0;
        const M: f64 = 1_000_000.0;
        const G: f64 = 1_000_000_000.0;
        const T: f64 = 1_000_000_000_000.0;
        const P: f64 = 1_000_000_000_000_000.0;

        if bytes >= P {
            let v = bytes / P;
            if v < 10.0 {
                format!("{:.1}P", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}P", v.floor())
            }
        } else if bytes >= T {
            let v = bytes / T;
            if v < 10.0 {
                format!("{:.1}T", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}T", v.floor())
            }
        } else if bytes >= G {
            let v = bytes / G;
            if v < 10.0 {
                format!("{:.1}G", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}G", v.floor())
            }
        } else if bytes >= M {
            let v = bytes / M;
            if v < 10.0 {
                format!("{:.1}M", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}M", v.floor())
            }
        } else {
            let v = bytes / K;
            if v < 10.0 {
                format!("{:.1}K", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}K", v.floor())
            }
        }
    }

    /// 二进制单位人类可读格式
    fn humanize_binary(&self, bytes: f64) -> String {
        const K: f64 = 1024.0;
        const M: f64 = 1024.0 * 1024.0;
        const G: f64 = 1024.0 * 1024.0 * 1024.0;
        const T: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
        const P: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0;

        if bytes >= P {
            let v = bytes / P;
            if v < 10.0 {
                format!("{:.1}Pi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Pi", v.floor())
            }
        } else if bytes >= T {
            let v = bytes / T;
            if v < 10.0 {
                format!("{:.1}Ti", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Ti", v.floor())
            }
        } else if bytes >= G {
            let v = bytes / G;
            if v < 10.0 {
                format!("{:.1}Gi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Gi", v.floor())
            }
        } else if bytes >= M {
            let v = bytes / M;
            if v < 10.0 {
                format!("{:.1}Mi", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Mi", v.floor())
            }
        } else {
            let v = bytes / K;
            if v < 10.0 {
                format!("{:.1}Ki", (v * 10.0).round() / 10.0)
            } else {
                format!("{:.0}Ki", v.floor())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scale_bytes() {
        let converter = UnitConverter {
            unit: Some(Unit::Bytes),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.scale(1, Unit::Bytes), 1024);
        assert_eq!(converter.scale(1024, Unit::Bytes), 1024 * 1024);
    }

    #[test]
    fn test_scale_kibi() {
        let converter = UnitConverter {
            unit: Some(Unit::Kibi),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.scale(1024, Unit::Kibi), 1024);
    }

    #[test]
    fn test_scale_mebi() {
        let converter = UnitConverter {
            unit: Some(Unit::Mebi),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.scale(1024, Unit::Mebi), 1);
        assert_eq!(converter.scale(2048, Unit::Mebi), 2);
    }

    #[test]
    fn test_scale_gibi() {
        let converter = UnitConverter {
            unit: Some(Unit::Gibi),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.scale(1024 * 1024, Unit::Gibi), 1);
    }

    #[test]
    fn test_scale_kilo() {
        let converter = UnitConverter {
            unit: Some(Unit::Kilo),
            human_readable: false,
            si: true,
        };
        // 1 KiB = 1024 bytes = 1.024 KB
        assert_eq!(converter.scale(1000, Unit::Kilo), 1024);
    }

    #[test]
    fn test_humanize_binary_small() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1 KiB = 1024 bytes
        assert_eq!(converter.humanize(1), "1.0Ki");
    }

    #[test]
    fn test_humanize_binary_large() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1 GiB = 1024 * 1024 KiB
        assert_eq!(converter.humanize(1024 * 1024), "1.0Gi");
    }

    #[test]
    fn test_humanize_si() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: true,
        };
        // 1000 KiB ≈ 1.024 MB
        let result = converter.humanize(1000);
        assert!(result.starts_with("1.0") && result.ends_with("M"));
    }

    #[test]
    fn test_convert_default() {
        let converter = UnitConverter {
            unit: None,
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.convert(1024), "1024");
    }

    #[test]
    fn test_convert_human_readable() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        let result = converter.convert(1024);
        assert!(result.ends_with("Mi") || result.ends_with("Ki"));
    }

    #[test]
    fn test_humanize_zero() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        assert_eq!(converter.humanize(0), "0B");
    }
}
