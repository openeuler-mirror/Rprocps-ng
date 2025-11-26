//! 单位转换集成测试
//!
//! 测试 UnitConverter 与 CLI 的集成，以及端到端的单位转换功能

use clap::Parser;
use free::cli::Cli;
use free::units::UnitConverter;

#[test]
fn test_unit_converter_from_cli_bytes() {
    let cli = Cli::parse_from(["free", "-b"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 1 KiB = 1024 bytes
    assert_eq!(converter.convert(1), "1024");
    assert_eq!(converter.convert(10), "10240");
}

#[test]
fn test_unit_converter_from_cli_kibi() {
    let cli = Cli::parse_from(["free", "-k"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // KiB 保持不变
    assert_eq!(converter.convert(1024), "1024");
}

#[test]
fn test_unit_converter_from_cli_mebi() {
    let cli = Cli::parse_from(["free", "-m"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 1024 KiB = 1 MiB
    assert_eq!(converter.convert(1024), "1");
    assert_eq!(converter.convert(2048), "2");
}

#[test]
fn test_unit_converter_from_cli_gibi() {
    let cli = Cli::parse_from(["free", "-g"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 1024 * 1024 KiB = 1 GiB
    assert_eq!(converter.convert(1024 * 1024), "1");
}

#[test]
fn test_unit_converter_from_cli_human_readable() {
    let cli = Cli::parse_from(["free", "-h"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 人类可读格式应该包含单位后缀
    let result = converter.convert(1024);
    assert!(result.ends_with("Mi") || result.ends_with("Ki"));
    
    let result = converter.convert(1024 * 1024);
    assert!(result.ends_with("Gi"));
}

#[test]
fn test_unit_converter_from_cli_si_units() {
    let cli = Cli::parse_from(["free", "--si"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // SI 单位使用 1000 为基数
    let result = converter.convert(1000);
    // 1000 KiB = 1024000 bytes = 1024 KB
    assert_eq!(result, "1024");
}

#[test]
fn test_unit_converter_from_cli_human_si() {
    let cli = Cli::parse_from(["free", "-h", "--si"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // SI 人类可读格式
    let result = converter.convert(1000);
    assert!(result.ends_with("M") && !result.ends_with("Mi"));
}

#[test]
fn test_unit_converter_decimal_units() {
    // 测试所有十进制单位
    // 注意：输入是 KiB，输出是十进制单位
    let units = vec![
        ("--kilo", 1000u64, "1024"),      // 1000 KiB = 1024000 bytes = 1024 KB
        ("--mega", 1000u64, "1"),         // 1000 KiB = 1024000 bytes ≈ 1 MB
        ("--giga", 1_000_000u64, "1"),    // 1000000 KiB = 1024000000 bytes ≈ 1 GB
    ];
    
    for (flag, kib_value, expected) in units {
        let cli = Cli::parse_from(["free", flag]);
        let converter = UnitConverter::from_cli(&cli);
        assert_eq!(converter.convert(kib_value), expected,
                   "单位 {} 转换 {} KiB 应该得到 {}", flag, kib_value, expected);
    }
}

#[test]
fn test_unit_converter_binary_units() {
    // 测试所有二进制单位
    let units = vec![
        ("-k", 1024u64, "1024"),
        ("-m", 1024 * 1024, "1024"),
        ("-g", 1024 * 1024 * 1024, "1024"),
    ];
    
    for (flag, kib_value, expected) in units {
        let cli = Cli::parse_from(["free", flag]);
        let converter = UnitConverter::from_cli(&cli);
        assert_eq!(converter.convert(kib_value), expected);
    }
}

#[test]
fn test_unit_converter_zero_value() {
    let cli = Cli::parse_from(["free", "-h"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 零值应该显示为 "0B"
    assert_eq!(converter.convert(0), "0B");
}

#[test]
fn test_unit_converter_large_values() {
    let cli = Cli::parse_from(["free", "-h"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 测试大值（接近 u64::MAX）
    let large_value = u64::MAX / 2 / 1024; // 避免溢出
    let result = converter.convert(large_value);
    
    // 应该使用 Pi 或 Ti 单位
    assert!(result.ends_with("Pi") || result.ends_with("Ti"));
}

#[test]
fn test_unit_converter_si_with_binary_flag() {
    // 当同时指定 SI 和二进制单位时，SI 应该转换单位
    let cli = Cli::parse_from(["free", "-k", "--si"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 应该使用 Kilo（十进制）而不是 Kibi
    let result = converter.convert(1000);
    assert_eq!(result, "1024");
}

#[test]
fn test_unit_converter_default_no_flags() {
    let cli = Cli::parse_from(["free"]);
    let converter = UnitConverter::from_cli(&cli);
    
    // 默认应该是 KiB（不转换）
    assert_eq!(converter.convert(1024), "1024");
    assert_eq!(converter.convert(2048), "2048");
}
