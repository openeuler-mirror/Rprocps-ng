//! 单位转换模块
//!
//! 提供内存单位转换功能，支持二进制单位（KiB, MiB 等）和十进制单位（KB, MB 等）。
//!
//! # 单位类型
//!
//! - **二进制单位**（1024 进制）：Bytes, Kibi, Mebi, Gibi, Tebi, Pebi
//! - **十进制单位**（1000 进制，SI 单位）：Kilo, Mega, Giga, Tera, Peta
//!
//! # 示例
//!
//! ```
//! use free::cli::Cli;
//! use free::units::UnitConverter;
//! use clap::Parser;
//!
//! let cli = Cli::parse_from(["free", "-m"]);
//! let converter = UnitConverter::from_cli(&cli);
//! let result = converter.convert(1024); // 1024 KiB = 1 MiB
//! assert_eq!(result, "1");
//! ```

use crate::cli::Cli;

/// 内存单位类型
///
/// 定义了所有支持的内存单位，包括二进制单位（1024 进制）和十进制单位（1000 进制）。
///
/// # 二进制单位（IEC 标准）
///
/// | 单位 | 缩写 | 字节数 |
/// |------|------|--------|
/// | Bytes | B | 1 |
/// | Kibi | KiB | 1024 |
/// | Mebi | MiB | 1024² |
/// | Gibi | GiB | 1024³ |
/// | Tebi | TiB | 1024⁴ |
/// | Pebi | PiB | 1024⁵ |
///
/// # 十进制单位（SI 标准）
///
/// | 单位 | 缩写 | 字节数 |
/// |------|------|--------|
/// | Kilo | KB | 1000 |
/// | Mega | MB | 1000² |
/// | Giga | GB | 1000³ |
/// | Tera | TB | 1000⁴ |
/// | Peta | PB | 1000⁵ |
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// 字节（Bytes）
    ///
    /// 最小的存储单位，1 字节 = 8 位。
    Bytes,

    /// 千字节（KB，1000 字节）
    ///
    /// SI 十进制单位，1 KB = 1000 字节。
    Kilo,

    /// 兆字节（MB，1000² 字节）
    ///
    /// SI 十进制单位，1 MB = 1,000,000 字节。
    Mega,

    /// 吉字节（GB，1000³ 字节）
    ///
    /// SI 十进制单位，1 GB = 1,000,000,000 字节。
    Giga,

    /// 太字节（TB，1000⁴ 字节）
    ///
    /// SI 十进制单位，1 TB = 1,000,000,000,000 字节。
    Tera,

    /// 拍字节（PB，1000⁵ 字节）
    ///
    /// SI 十进制单位，1 PB = 1,000,000,000,000,000 字节。
    Peta,

    /// 千字节（KiB，1024 字节）
    ///
    /// IEC 二进制单位，1 KiB = 1024 字节。
    Kibi,

    /// 兆字节（MiB，1024² 字节）
    ///
    /// IEC 二进制单位，1 MiB = 1,048,576 字节。
    Mebi,

    /// 吉字节（GiB，1024³ 字节）
    ///
    /// IEC 二进制单位，1 GiB = 1,073,741,824 字节。
    Gibi,

    /// 太字节（TiB，1024⁴ 字节）
    ///
    /// IEC 二进制单位，1 TiB = 1,099,511,627,776 字节。
    Tebi,

    /// 拍字节（PiB，1024⁵ 字节）
    ///
    /// IEC 二进制单位，1 PiB = 1,125,899,906,842,624 字节。
    Pebi,
}

/// 单位转换器
///
/// 负责将内存值从 KiB 转换为用户指定的单位，或转换为人类可读格式。
///
/// # 功能
///
/// - 支持所有二进制单位（Bytes, KiB, MiB, GiB, TiB, PiB）
/// - 支持所有十进制单位（KB, MB, GB, TB, PB）
/// - 支持人类可读格式（自动选择合适单位）
/// - 支持 SI 模式（使用 1000 进制）
///
/// # 示例
///
/// ```
/// use free::cli::Cli;
/// use free::units::UnitConverter;
/// use clap::Parser;
///
/// // 使用 MiB 单位
/// let cli = Cli::parse_from(["free", "-m"]);
/// let converter = UnitConverter::from_cli(&cli);
/// assert_eq!(converter.convert(1024), "1"); // 1024 KiB = 1 MiB
///
/// // 使用人类可读格式
/// let cli = Cli::parse_from(["free", "-h"]);
/// let converter = UnitConverter::from_cli(&cli);
/// let result = converter.convert(1024 * 1024);
/// assert!(result.ends_with("Gi")); // 1 GiB
/// ```
pub struct UnitConverter {
    /// 目标单位
    ///
    /// `None` 表示使用默认单位 KiB。
    unit: Option<Unit>,

    /// 是否使用人类可读格式
    ///
    /// 启用后，自动选择合适的单位并显示单位后缀（如 "1.5Gi"）。
    human_readable: bool,

    /// 是否使用 SI 单位（十进制）
    ///
    /// 启用后，使用 1000 作为转换因子而非 1024。
    si: bool,
}

impl UnitConverter {
    /// 从命令行参数创建转换器
    ///
    /// 根据命令行参数自动选择合适的单位和转换模式。
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 配置好的 `UnitConverter` 实例。
    ///
    /// # 单位选择优先级
    ///
    /// 1. 显式指定的十进制单位（--kilo, --mega 等）
    /// 2. 如果指定了 --si，将二进制单位转换为对应的十进制单位
    /// 3. 显式指定的二进制单位（-k, -m 等）
    /// 4. 如果只指定了 --si，默认使用 Kilo
    /// 5. 默认使用 KiB
    pub fn from_cli(cli: &Cli) -> Self {
        let unit = Self::select_unit(cli);

        Self {
            unit,
            human_readable: cli.human_readable,
            si: cli.si,
        }
    }

    /// 根据命令行参数选择单位
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 选择的单位，`None` 表示使用默认 KiB。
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
    /// 将 KiB 单位的值转换为目标单位的字符串表示。
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    ///
    /// # 返回值
    ///
    /// - 如果启用了人类可读格式，返回带单位后缀的字符串（如 "1.5Gi"）
    /// - 否则返回转换后的数值字符串
    ///
    /// # 示例
    ///
    /// ```
    /// use free::cli::Cli;
    /// use free::units::UnitConverter;
    /// use clap::Parser;
    ///
    /// let cli = Cli::parse_from(["free", "-m"]);
    /// let converter = UnitConverter::from_cli(&cli);
    /// assert_eq!(converter.convert(2048), "2"); // 2048 KiB = 2 MiB
    /// ```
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
    ///
    /// 将 KiB 单位的值转换为指定单位的整数值。
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    /// * `unit` - 目标单位
    ///
    /// # 返回值
    ///
    /// 转换后的整数值（向下取整）。
    ///
    /// # 转换公式
    ///
    /// - 二进制单位：`value_kib * 1024 / (1024^n)`
    /// - 十进制单位：`value_kib * 1024 / (1000^n)`
    ///
    /// # 溢出处理
    ///
    /// 使用 `saturating_mul` 防止乘法溢出。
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
            Unit::Pebi => value_kib / (1024_u64 * 1024 * 1024 * 1024),
        }
    }

    /// 转换为人类可读格式
    ///
    /// 自动选择合适的单位，并格式化为易读的字符串。
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    ///
    /// # 返回值
    ///
    /// 带单位后缀的字符串，格式规则：
    /// - 值小于 10 时显示一位小数（如 "1.5Gi"）
    /// - 值大于等于 10 时显示整数（如 "15Gi"）
    /// - 零值显示为 "0B"
    ///
    /// # 单位选择
    ///
    /// - SI 模式：使用 K, M, G, T, P 后缀
    /// - 二进制模式：使用 Ki, Mi, Gi, Ti, Pi 后缀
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
    ///
    /// 使用 1000 进制转换，后缀为 K, M, G, T, P。
    ///
    /// # 参数
    ///
    /// * `bytes` - 字节数（浮点数）
    ///
    /// # 返回值
    ///
    /// 格式化的字符串，如 "1.5G" 或 "15G"。
    fn humanize_si(&self, bytes: f64) -> String {
        const K: f64 = 1_000.0;
        const M: f64 = 1_000_000.0;
        const G: f64 = 1_000_000_000.0;
        const T: f64 = 1_000_000_000_000.0;
        const P: f64 = 1_000_000_000_000_000.0;

        if bytes >= P {
            Self::format_human_value(bytes / P, "P")
        } else if bytes >= T {
            Self::format_human_value(bytes / T, "T")
        } else if bytes >= G {
            Self::format_human_value(bytes / G, "G")
        } else if bytes >= M {
            Self::format_human_value(bytes / M, "M")
        } else {
            Self::format_human_value(bytes / K, "K")
        }
    }

    /// 二进制单位人类可读格式
    ///
    /// 使用 1024 进制转换，后缀为 Ki, Mi, Gi, Ti, Pi。
    ///
    /// # 参数
    ///
    /// * `bytes` - 字节数（浮点数）
    ///
    /// # 返回值
    ///
    /// 格式化的字符串，如 "1.5Gi" 或 "15Gi"。
    fn humanize_binary(&self, bytes: f64) -> String {
        const K: f64 = 1024.0;
        const M: f64 = 1024.0 * 1024.0;
        const G: f64 = 1024.0 * 1024.0 * 1024.0;
        const T: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
        const P: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0;

        if bytes >= P {
            Self::format_human_value(bytes / P, "Pi")
        } else if bytes >= T {
            Self::format_human_value(bytes / T, "Ti")
        } else if bytes >= G {
            Self::format_human_value(bytes / G, "Gi")
        } else if bytes >= M {
            Self::format_human_value(bytes / M, "Mi")
        } else {
            Self::format_human_value(bytes / K, "Ki")
        }
    }

    /// 格式化人类可读值
    ///
    /// 根据值的大小决定显示格式：
    /// - 值小于 10：显示一位小数
    /// - 值大于等于 10：显示整数
    ///
    /// # 参数
    ///
    /// * `value` - 转换后的数值
    /// * `suffix` - 单位后缀
    ///
    /// # 返回值
    ///
    /// 格式化的字符串。
    fn format_human_value(value: f64, suffix: &str) -> String {
        if value < 10.0 {
            format!("{:.1}{}", (value * 10.0).round() / 10.0, suffix)
        } else {
            format!("{:.0}{}", value.floor(), suffix)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== 二进制单位转换测试 ==========

    /// 测试 Bytes 单位转换
    #[test]
    fn test_scale_bytes() {
        let converter = UnitConverter {
            unit: Some(Unit::Bytes),
            human_readable: false,
            si: false,
        };
        // 1 KiB = 1024 bytes
        assert_eq!(converter.scale(1, Unit::Bytes), 1024);
        // 1024 KiB = 1 MiB = 1048576 bytes
        assert_eq!(converter.scale(1024, Unit::Bytes), 1024 * 1024);
    }

    /// 测试 Kibi (KiB) 单位转换
    #[test]
    fn test_scale_kibi() {
        let converter = UnitConverter {
            unit: Some(Unit::Kibi),
            human_readable: false,
            si: false,
        };
        // KiB 保持不变
        assert_eq!(converter.scale(1, Unit::Kibi), 1);
        assert_eq!(converter.scale(1024, Unit::Kibi), 1024);
        assert_eq!(converter.scale(2048, Unit::Kibi), 2048);
    }

    /// 测试 Mebi (MiB) 单位转换
    #[test]
    fn test_scale_mebi() {
        let converter = UnitConverter {
            unit: Some(Unit::Mebi),
            human_readable: false,
            si: false,
        };
        // 1024 KiB = 1 MiB
        assert_eq!(converter.scale(1024, Unit::Mebi), 1);
        assert_eq!(converter.scale(2048, Unit::Mebi), 2);
        assert_eq!(converter.scale(512, Unit::Mebi), 0); // 向下取整
    }

    /// 测试 Gibi (GiB) 单位转换
    #[test]
    fn test_scale_gibi() {
        let converter = UnitConverter {
            unit: Some(Unit::Gibi),
            human_readable: false,
            si: false,
        };
        // 1024 * 1024 KiB = 1 GiB
        assert_eq!(converter.scale(1024 * 1024, Unit::Gibi), 1);
        assert_eq!(converter.scale(2 * 1024 * 1024, Unit::Gibi), 2);
    }

    /// 测试 Tebi (TiB) 单位转换
    #[test]
    fn test_scale_tebi() {
        let converter = UnitConverter {
            unit: Some(Unit::Tebi),
            human_readable: false,
            si: false,
        };
        // 1024^3 KiB = 1 TiB
        assert_eq!(converter.scale(1024 * 1024 * 1024, Unit::Tebi), 1);
    }

    /// 测试 Pebi (PiB) 单位转换
    #[test]
    fn test_scale_pebi() {
        let converter = UnitConverter {
            unit: Some(Unit::Pebi),
            human_readable: false,
            si: false,
        };
        // 1 PiB = 1024^4 KiB
        // scale 函数中 Pebi 的除数是 1024^4
        let one_pib_in_kib = 1024_u64 * 1024 * 1024 * 1024;
        assert_eq!(converter.scale(one_pib_in_kib, Unit::Pebi), 1);
        // 2 PiB
        assert_eq!(converter.scale(2 * one_pib_in_kib, Unit::Pebi), 2);
    }

    // ========== 十进制单位转换测试 ==========

    /// 测试 Kilo (KB) 单位转换
    #[test]
    fn test_scale_kilo() {
        let converter = UnitConverter {
            unit: Some(Unit::Kilo),
            human_readable: false,
            si: true,
        };
        // 1000 KiB = 1024000 bytes = 1024 KB
        assert_eq!(converter.scale(1000, Unit::Kilo), 1024);
        // 1 KiB = 1024 bytes = 1.024 KB ≈ 1 KB
        assert_eq!(converter.scale(1, Unit::Kilo), 1);
    }

    /// 测试 Mega (MB) 单位转换
    #[test]
    fn test_scale_mega() {
        let converter = UnitConverter {
            unit: Some(Unit::Mega),
            human_readable: false,
            si: true,
        };
        // 1000 KiB = 1024000 bytes ≈ 1 MB
        assert_eq!(converter.scale(1000, Unit::Mega), 1);
        // 10000 KiB = 10240000 bytes ≈ 10 MB
        assert_eq!(converter.scale(10000, Unit::Mega), 10);
    }

    /// 测试 Giga (GB) 单位转换
    #[test]
    fn test_scale_giga() {
        let converter = UnitConverter {
            unit: Some(Unit::Giga),
            human_readable: false,
            si: true,
        };
        // 1000000 KiB = 1024000000 bytes ≈ 1 GB
        assert_eq!(converter.scale(1_000_000, Unit::Giga), 1);
    }

    /// 测试 Tera (TB) 单位转换
    #[test]
    fn test_scale_tera() {
        let converter = UnitConverter {
            unit: Some(Unit::Tera),
            human_readable: false,
            si: true,
        };
        // 1000000000 KiB ≈ 1 TB
        assert_eq!(converter.scale(1_000_000_000, Unit::Tera), 1);
    }

    /// 测试 Peta (PB) 单位转换
    #[test]
    fn test_scale_peta() {
        let converter = UnitConverter {
            unit: Some(Unit::Peta),
            human_readable: false,
            si: true,
        };
        // 1000000000000 KiB ≈ 1 PB
        assert_eq!(converter.scale(1_000_000_000_000, Unit::Peta), 1);
    }

    // ========== 人类可读格式测试（二进制） ==========

    /// 测试二进制人类可读格式 - 小值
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

    /// 测试二进制人类可读格式 - MiB 级别
    #[test]
    fn test_humanize_binary_mebi() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1024 KiB = 1 MiB
        assert_eq!(converter.humanize(1024), "1.0Mi");
    }

    /// 测试二进制人类可读格式 - GiB 级别
    #[test]
    fn test_humanize_binary_gibi() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1024 * 1024 KiB = 1 GiB
        assert_eq!(converter.humanize(1024 * 1024), "1.0Gi");
    }

    /// 测试二进制人类可读格式 - TiB 级别
    #[test]
    fn test_humanize_binary_tebi() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1024^3 KiB = 1 TiB
        assert_eq!(converter.humanize(1024 * 1024 * 1024), "1.0Ti");
    }

    /// 测试二进制人类可读格式 - PiB 级别
    #[test]
    fn test_humanize_binary_pebi() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1024^4 KiB = 1 PiB
        let one_pib_in_kib = 1024_u64 * 1024 * 1024 * 1024;
        assert_eq!(converter.humanize(one_pib_in_kib), "1.0Pi");
    }

    // ========== 人类可读格式测试（SI） ==========

    /// 测试 SI 人类可读格式 - MB 级别
    #[test]
    fn test_humanize_si_mega() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: true,
        };
        // 1000 KiB ≈ 1.024 MB
        let result = converter.humanize(1000);
        assert!(result.starts_with("1.0") && result.ends_with("M"));
    }

    /// 测试 SI 人类可读格式 - GB 级别
    #[test]
    fn test_humanize_si_giga() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: true,
        };
        // 1000000 KiB ≈ 1.024 GB
        let result = converter.humanize(1_000_000);
        assert!(result.starts_with("1.0") && result.ends_with("G"));
    }

    /// 测试 SI 人类可读格式 - TB 级别
    #[test]
    fn test_humanize_si_tera() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: true,
        };
        // 1000000000 KiB ≈ 1.024 TB
        let result = converter.humanize(1_000_000_000);
        assert!(result.starts_with("1.0") && result.ends_with("T"));
    }

    // ========== 小数规则测试 ==========

    /// 测试值小于 10 时显示一位小数
    #[test]
    fn test_humanize_decimal_less_than_10() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 1.5 MiB = 1536 KiB
        let result = converter.humanize(1536);
        assert_eq!(result, "1.5Mi");
    }

    /// 测试值大于等于 10 时显示整数
    #[test]
    fn test_humanize_integer_greater_than_10() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 15 MiB = 15360 KiB
        let result = converter.humanize(15360);
        assert_eq!(result, "15Mi");
    }

    // ========== 边界值测试 ==========

    /// 测试零值
    #[test]
    fn test_humanize_zero() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        assert_eq!(converter.humanize(0), "0B");
    }

    /// 测试零值转换（非人类可读）
    #[test]
    fn test_convert_zero() {
        let converter = UnitConverter {
            unit: Some(Unit::Mebi),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.convert(0), "0");
    }

    /// 测试大值（接近 u64::MAX）
    #[test]
    fn test_large_value() {
        let converter = UnitConverter {
            unit: None,
            human_readable: true,
            si: false,
        };
        // 使用一个大值但不会溢出的值
        let large_value = u64::MAX / 2 / 1024;
        let result = converter.humanize(large_value);
        // 应该使用 Pi 或 Ti 单位
        assert!(result.ends_with("Pi") || result.ends_with("Ti"));
    }

    /// 测试溢出保护
    #[test]
    fn test_overflow_protection() {
        let converter = UnitConverter {
            unit: Some(Unit::Bytes),
            human_readable: false,
            si: false,
        };
        // 使用 saturating_mul 应该防止溢出
        let result = converter.scale(u64::MAX, Unit::Bytes);
        assert_eq!(result, u64::MAX); // saturating_mul 返回 MAX
    }

    // ========== convert 方法测试 ==========

    /// 测试默认转换（KiB）
    #[test]
    fn test_convert_default() {
        let converter = UnitConverter {
            unit: None,
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.convert(1024), "1024");
        assert_eq!(converter.convert(2048), "2048");
    }

    /// 测试人类可读转换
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

    /// 测试指定单位转换
    #[test]
    fn test_convert_with_unit() {
        let converter = UnitConverter {
            unit: Some(Unit::Mebi),
            human_readable: false,
            si: false,
        };
        assert_eq!(converter.convert(1024), "1");
        assert_eq!(converter.convert(2048), "2");
    }

    // ========== Unit 枚举测试 ==========

    /// 测试 Unit 枚举的 Clone 和 Copy
    #[test]
    fn test_unit_clone_copy() {
        let unit = Unit::Mebi;
        let cloned = unit;
        assert_eq!(unit, cloned);
    }

    /// 测试 Unit 枚举的 Debug
    #[test]
    fn test_unit_debug() {
        let unit = Unit::Gibi;
        let debug_str = format!("{:?}", unit);
        assert_eq!(debug_str, "Gibi");
    }

    /// 测试 Unit 枚举的 PartialEq
    #[test]
    fn test_unit_partial_eq() {
        assert_eq!(Unit::Bytes, Unit::Bytes);
        assert_ne!(Unit::Bytes, Unit::Kibi);
        assert_eq!(Unit::Kilo, Unit::Kilo);
        assert_ne!(Unit::Kilo, Unit::Kibi);
    }
}
