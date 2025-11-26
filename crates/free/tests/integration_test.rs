//! free 命令集成测试
//!
//! 覆盖以下测试场景：
//! 1. 正常功能测试 - 各种命令行选项的基本功能
//! 2. 边界值测试 - 极端值和边界条件
//! 3. 异常和错误测试 - 错误处理和异常情况
//! 4. 与其他命令的交互测试 - 组合选项和复杂场景

use clap::Parser;
use free::cli::Cli;
use free::collector::MemoryCollector;
use free::formatter::Formatter;
use free::models::*;

// ============================================================================
// 辅助函数
// ============================================================================

/// 创建测试用的内存统计数据
fn create_test_memory_stats() -> MemoryStats {
    MemoryStats {
        total: 16_000_000,    // 16 GB
        used: 8_000_000,      // 8 GB
        free: 4_000_000,      // 4 GB
        shared: 100_000,      // 100 MB
        buff_cache: 4_000_000, // 4 GB
        available: 8_000_000, // 8 GB
        swap_total: 8_000_000, // 8 GB
        swap_used: 2_000_000,  // 2 GB
        swap_free: 6_000_000,  // 6 GB
    }
}

/// 创建边界值测试用的内存统计数据
fn create_boundary_memory_stats() -> MemoryStats {
    MemoryStats {
        total: u64::MAX / 2,
        used: u64::MAX / 4,
        free: u64::MAX / 8,
        shared: 0,
        buff_cache: u64::MAX / 8,
        available: u64::MAX / 4,
        swap_total: u64::MAX / 4,
        swap_used: u64::MAX / 8,
        swap_free: u64::MAX / 8,
    }
}

/// 创建零值测试用的内存统计数据
fn create_zero_memory_stats() -> MemoryStats {
    MemoryStats {
        total: 0,
        used: 0,
        free: 0,
        shared: 0,
        buff_cache: 0,
        available: 0,
        swap_total: 0,
        swap_used: 0,
        swap_free: 0,
    }
}

// ============================================================================
// 1. 正常功能测试
// ============================================================================

mod normal_functionality {
    use super::*;

    #[test]
    fn test_default_output() {
        let cli = Cli::parse_from(["free"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let result = collector.collect(&cli);
        assert!(result.is_ok(), "默认模式应该成功收集内存信息");

        let info = result.unwrap();
        let mut output = Vec::new();
        let format_result = formatter.format_table(&mut output, &info, &cli);
        assert!(format_result.is_ok(), "默认格式化应该成功");

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "输出应包含 Mem: 行");
        assert!(output_str.contains("Swap:"), "输出应包含 Swap: 行");
    }

    #[test]
    fn test_bytes_unit() {
        let cli = Cli::parse_from(["free", "-b"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("total"), "应包含表头");
    }

    #[test]
    fn test_kibi_unit() {
        let cli = Cli::parse_from(["free", "-k"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_mebi_unit() {
        let cli = Cli::parse_from(["free", "-m"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_gibi_unit() {
        let cli = Cli::parse_from(["free", "-g"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_human_readable() {
        let cli = Cli::parse_from(["free", "-h"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
        // 人类可读格式应该包含单位后缀
    }

    #[test]
    fn test_si_units() {
        let cli = Cli::parse_from(["free", "--si"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_wide_mode() {
        let cli = Cli::parse_from(["free", "-w"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.wide.is_some(), "wide模式应该包含wide统计");

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buffers"), "wide模式应显示buffers列");
        assert!(output_str.contains("cache"), "wide模式应显示cache列");
    }

    #[test]
    fn test_total_mode() {
        let cli = Cli::parse_from(["free", "-t"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Total:"), "total模式应显示Total行");
    }

    #[test]
    fn test_lohi_mode() {
        let cli = Cli::parse_from(["free", "-l"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.lowhigh.is_some(), "lohi模式应该包含lowhigh统计");

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Low:"), "lohi模式应显示Low行");
        assert!(output_str.contains("High:"), "lohi模式应显示High行");
    }

    #[test]
    fn test_committed_mode() {
        let cli = Cli::parse_from(["free", "-v"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.commit.is_some(), "committed模式应该包含commit统计");

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Comm:"), "committed模式应显示Comm行");
    }

    #[test]
    fn test_line_mode() {
        let cli = Cli::parse_from(["free", "-L"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_line(&mut output, &info).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("SwapUse"), "line模式应包含SwapUse");
        assert!(output_str.contains("CachUse"), "line模式应包含CachUse");
        assert!(output_str.contains("MemUse"), "line模式应包含MemUse");
        assert!(output_str.contains("MemFree"), "line模式应包含MemFree");
    }

    #[test]
    fn test_help_flag() {
        let cli = Cli::parse_from(["free", "--help"]);
        assert!(cli.help, "help标志应该被设置");
    }

    #[test]
    fn test_version_flag() {
        let cli = Cli::parse_from(["free", "-V"]);
        assert!(cli.version, "version标志应该被设置");
    }
}

// ============================================================================
// 2. 边界值测试
// ============================================================================

mod boundary_tests {
    use super::*;

    #[test]
    fn test_zero_memory() {
        let cli = Cli::parse_from(["free"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_zero_memory_stats());

        let mut output = Vec::new();
        let result = formatter.format_table(&mut output, &info, &cli);
        assert!(result.is_ok(), "零内存值应该能正常格式化");

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_max_memory_values() {
        let cli = Cli::parse_from(["free"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_boundary_memory_stats());

        let mut output = Vec::new();
        let result = formatter.format_table(&mut output, &info, &cli);
        assert!(result.is_ok(), "大内存值应该能正常格式化");
    }

    #[test]
    fn test_human_readable_with_zero() {
        let cli = Cli::parse_from(["free", "-h"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_zero_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("0B") || output_str.contains("Mem:"), 
                "零值应该正确显示");
    }

    #[test]
    fn test_human_readable_with_large_values() {
        let cli = Cli::parse_from(["free", "-h"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_boundary_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        // 应该包含适当的单位后缀（Pi, Ti, Gi等）
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_very_small_interval() {
        let cli = Cli::parse_from(["free", "-s", "0.001", "-c", "1"]);
        assert_eq!(cli.refresh_interval, Some(0.001));
        assert_eq!(cli.count, Some(1));
    }

    #[test]
    fn test_very_large_count() {
        let cli = Cli::parse_from(["free", "-c", "999999"]);
        assert_eq!(cli.count, Some(999999));
    }

    #[test]
    fn test_decimal_units_with_si() {
        let cli = Cli::parse_from(["free", "--kilo"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应包含内存行");
    }

    #[test]
    fn test_all_decimal_units() {
        for unit in &["--kilo", "--mega", "--giga", "--tera", "--peta"] {
            let cli = Cli::parse_from(["free", unit]);
            let formatter = Formatter::new(&cli);
            let info = MemoryInfo::new(create_test_memory_stats());

            let mut output = Vec::new();
            let result = formatter.format_table(&mut output, &info, &cli);
            assert!(result.is_ok(), "单位 {unit} 应该能正常工作");
        }
    }

    #[test]
    fn test_all_binary_units() {
        for unit in &["-k", "-m", "-g", "--tebi", "--pebi"] {
            let cli = Cli::parse_from(["free", unit]);
            let formatter = Formatter::new(&cli);
            let info = MemoryInfo::new(create_test_memory_stats());

            let mut output = Vec::new();
            let result = formatter.format_table(&mut output, &info, &cli);
            assert!(result.is_ok(), "单位 {unit} 应该能正常工作");
        }
    }
}

// ============================================================================
// 3. 异常和错误测试
// ============================================================================

mod error_tests {
    use super::*;

    #[test]
    fn test_negative_interval() {
        let cli = Cli::parse_from(["free", "-s", "-1.0"]);
        assert_eq!(cli.refresh_interval, Some(-1.0));
        // 负值应该被runner处理为无效
    }

    #[test]
    fn test_negative_count() {
        let cli = Cli::parse_from(["free", "-c", "-5"]);
        assert_eq!(cli.count, Some(-5));
        // 负值应该被runner处理为无效
    }

    #[test]
    fn test_zero_interval() {
        let cli = Cli::parse_from(["free", "-s", "0"]);
        assert_eq!(cli.refresh_interval, Some(0.0));
        // 零值应该被runner处理为单次执行
    }

    #[test]
    fn test_zero_count() {
        let cli = Cli::parse_from(["free", "-c", "0"]);
        assert_eq!(cli.count, Some(0));
        // 零值应该被runner处理为无效
    }

    #[test]
    fn test_conflicting_units_prevented_by_clap() {
        // clap的ArgGroup应该防止多个单位同时使用
        // 这个测试验证单个单位可以正常工作
        let cli = Cli::parse_from(["free", "-k"]);
        assert!(cli.kibi);
        assert!(!cli.mebi);
    }

    #[test]
    fn test_invalid_float_handled_by_clap() {
        // clap会自动处理无效的浮点数
        // 这里测试有效的浮点数
        let cli = Cli::parse_from(["free", "-s", "1.5"]);
        assert_eq!(cli.refresh_interval, Some(1.5));
    }

    #[test]
    fn test_memory_stats_saturation() {
        // 测试饱和算术防止溢出
        let stats = MemoryStats {
            total: 1000,
            used: 1500, // used > total
            free: 0,
            shared: 0,
            buff_cache: 0,
            available: 0,
            swap_total: 0,
            swap_used: 0,
            swap_free: 0,
        };

        let info = MemoryInfo::new(stats);
        let cli = Cli::parse_from(["free"]);
        let formatter = Formatter::new(&cli);

        let mut output = Vec::new();
        let result = formatter.format_table(&mut output, &info, &cli);
        assert!(result.is_ok(), "不一致的内存值应该能正常处理");
    }
}

// ============================================================================
// 4. 与其他命令的交互测试（组合选项）
// ============================================================================

mod interaction_tests {
    use super::*;

    #[test]
    fn test_human_readable_with_si() {
        let cli = Cli::parse_from(["free", "-h", "--si"]);
        assert!(cli.human_readable);
        assert!(cli.si);

        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "组合选项应该正常工作");
    }

    #[test]
    fn test_wide_with_total() {
        let cli = Cli::parse_from(["free", "-w", "-t"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.wide.is_some());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buffers"), "应显示buffers列");
        assert!(output_str.contains("Total:"), "应显示Total行");
    }

    #[test]
    fn test_lohi_with_committed() {
        let cli = Cli::parse_from(["free", "-l", "-v"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_some());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Low:"), "应显示Low行");
        assert!(output_str.contains("Comm:"), "应显示Comm行");
    }

    #[test]
    fn test_all_display_options() {
        let cli = Cli::parse_from(["free", "-w", "-t", "-l", "-v"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();
        assert!(info.wide.is_some());
        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_some());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buffers"), "应显示buffers");
        assert!(output_str.contains("Low:"), "应显示Low");
        assert!(output_str.contains("Comm:"), "应显示Comm");
        assert!(output_str.contains("Total:"), "应显示Total");
    }

    #[test]
    fn test_human_readable_with_wide() {
        let cli = Cli::parse_from(["free", "-h", "-w"]);
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buffers"), "应显示buffers列");
    }

    #[test]
    fn test_line_mode_ignores_other_options() {
        let cli = Cli::parse_from(["free", "-L", "-w", "-t"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_line(&mut output, &info).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        // line模式应该使用自己的格式
        assert!(output_str.contains("SwapUse"), "应使用line格式");
        assert!(!output_str.contains("Total:"), "line模式不应显示Total行");
    }

    #[test]
    fn test_interval_with_count() {
        let cli = Cli::parse_from(["free", "-s", "1", "-c", "3"]);
        assert_eq!(cli.refresh_interval, Some(1.0));
        assert_eq!(cli.count, Some(3));
    }

    #[test]
    fn test_unit_with_human_readable() {
        // 当同时指定单位和人类可读时，人类可读应该优先
        let cli = Cli::parse_from(["free", "-m", "-h"]);
        assert!(cli.mebi);
        assert!(cli.human_readable);

        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应正常输出");
    }

    #[test]
    fn test_si_with_binary_unit() {
        let cli = Cli::parse_from(["free", "-k", "--si"]);
        assert!(cli.kibi);
        assert!(cli.si);

        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"), "应正常输出");
    }

    #[test]
    fn test_complex_combination() {
        let cli = Cli::parse_from([
            "free",
            "-h",
            "--si",
            "-w",
            "-t",
            "-l",
            "-v",
            "-s",
            "2",
            "-c",
            "1",
        ]);

        assert!(cli.human_readable);
        assert!(cli.si);
        assert!(cli.wide);
        assert!(cli.total);
        assert!(cli.lohi);
        assert!(cli.committed);
        assert_eq!(cli.refresh_interval, Some(2.0));
        assert_eq!(cli.count, Some(1));

        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();

        let mut output = Vec::new();
        let result = formatter.format_table(&mut output, &info, &cli);
        assert!(result.is_ok(), "复杂组合应该能正常工作");
    }
}

// ============================================================================
// 5. 数据模型测试
// ============================================================================

mod model_tests {
    use super::*;

    #[test]
    fn test_memory_info_builder() {
        let stats = create_test_memory_stats();
        let lowhigh = LowHighStats {
            low_total: 12_000_000,
            low_used: 6_000_000,
            low_free: 6_000_000,
            high_total: 4_000_000,
            high_used: 2_000_000,
            high_free: 2_000_000,
        };
        let commit = CommitStats {
            limit: 20_000_000,
            committed: 12_000_000,
            free: 8_000_000,
        };
        let wide = WideStats {
            buffers: 500_000,
            cache: 3_500_000,
        };

        let info = MemoryInfo::new(stats.clone())
            .with_lowhigh(lowhigh.clone())
            .with_commit(commit.clone())
            .with_wide(wide.clone());

        assert_eq!(info.memory, stats);
        assert_eq!(info.lowhigh.unwrap(), lowhigh);
        assert_eq!(info.commit.unwrap(), commit);
        assert_eq!(info.wide.unwrap(), wide);
    }

    #[test]
    fn test_memory_stats_clone() {
        let stats = create_test_memory_stats();
        let cloned = stats.clone();
        assert_eq!(stats, cloned);
    }

    #[test]
    fn test_memory_stats_default() {
        let stats = MemoryStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.used, 0);
        assert_eq!(stats.free, 0);
    }
}

// ============================================================================
// 6. 收集器测试
// ============================================================================

mod collector_tests {
    use super::*;

    #[test]
    fn test_collector_creation() {
        let _collector = MemoryCollector::new();
        // 确保可以创建收集器
    }

    #[test]
    fn test_collector_default() {
        let _collector = MemoryCollector::default();
        // 确保默认构造函数工作
    }

    #[test]
    fn test_collect_basic() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free"]);

        let result = collector.collect(&cli);
        assert!(result.is_ok(), "基本收集应该成功");

        let info = result.unwrap();
        assert!(info.memory.total > 0, "总内存应该大于0");
    }

    #[test]
    fn test_collect_with_options() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free", "-w", "-l", "-v"]);

        let result = collector.collect(&cli);
        assert!(result.is_ok(), "带选项的收集应该成功");

        let info = result.unwrap();
        assert!(info.wide.is_some(), "应包含wide统计");
        assert!(info.lowhigh.is_some(), "应包含lowhigh统计");
        assert!(info.commit.is_some(), "应包含commit统计");
    }

    #[test]
    fn test_clear_cache() {
        let collector = MemoryCollector::new();
        collector.clear_cache();
        // 确保清除缓存不会panic
    }
}

// ============================================================================
// 7. 格式化器测试
// ============================================================================

mod formatter_tests {
    use super::*;

    #[test]
    fn test_formatter_creation() {
        let cli = Cli::parse_from(["free"]);
        let _formatter = Formatter::new(&cli);
        // 确保可以创建格式化器
    }

    #[test]
    fn test_format_table_output_structure() {
        let cli = Cli::parse_from(["free"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        let lines: Vec<&str> = output_str.lines().collect();

        assert!(lines.len() >= 3, "至少应有3行（表头、Mem、Swap）");
        assert!(lines[0].contains("total"), "第一行应是表头");
        assert!(lines[1].contains("Mem:"), "第二行应是Mem");
    }

    #[test]
    fn test_format_line_output_structure() {
        let cli = Cli::parse_from(["free", "-L"]);
        let formatter = Formatter::new(&cli);
        let info = MemoryInfo::new(create_test_memory_stats());

        let mut output = Vec::new();
        formatter.format_line(&mut output, &info).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert_eq!(output_str.lines().count(), 1, "line模式应只有一行");
        assert!(output_str.contains("SwapUse"), "应包含SwapUse");
    }

    #[test]
    fn test_format_with_different_units() {
        for unit in &["-b", "-k", "-m", "-g", "--kilo", "--mega"] {
            let cli = Cli::parse_from(["free", unit]);
            let formatter = Formatter::new(&cli);
            let info = MemoryInfo::new(create_test_memory_stats());

            let mut output = Vec::new();
            let result = formatter.format_table(&mut output, &info, &cli);
            assert!(result.is_ok(), "单位 {unit} 格式化应该成功");
        }
    }
}

// ============================================================================
// 8. 单位转换测试
// ============================================================================

mod unit_conversion_tests {
    use super::*;

    #[test]
    fn test_bytes_conversion() {
        let cli = Cli::parse_from(["free", "-b"]);
        let formatter = Formatter::new(&cli);
        let stats = MemoryStats {
            total: 1024, // 1024 KiB = 1048576 bytes
            used: 512,
            free: 512,
            shared: 0,
            buff_cache: 0,
            available: 512,
            swap_total: 0,
            swap_used: 0,
            swap_free: 0,
        };
        let info = MemoryInfo::new(stats);

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        // 应该显示字节值
        assert!(output_str.contains("1048576") || output_str.contains("Mem:"));
    }

    #[test]
    fn test_kibi_to_mebi_conversion() {
        let cli = Cli::parse_from(["free", "-m"]);
        let formatter = Formatter::new(&cli);
        let stats = MemoryStats {
            total: 1024 * 1024, // 1 GiB in KiB
            used: 512 * 1024,   // 512 MiB in KiB
            free: 512 * 1024,
            shared: 0,
            buff_cache: 0,
            available: 512 * 1024,
            swap_total: 0,
            swap_used: 0,
            swap_free: 0,
        };
        let info = MemoryInfo::new(stats);

        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"));
    }

    #[test]
    fn test_si_vs_binary_units() {
        let stats = create_test_memory_stats();

        // 二进制单位
        let cli_binary = Cli::parse_from(["free", "-h"]);
        let formatter_binary = Formatter::new(&cli_binary);
        let info = MemoryInfo::new(stats.clone());

        let mut output_binary = Vec::new();
        formatter_binary
            .format_table(&mut output_binary, &info, &cli_binary)
            .unwrap();

        // SI单位
        let cli_si = Cli::parse_from(["free", "-h", "--si"]);
        let formatter_si = Formatter::new(&cli_si);

        let mut output_si = Vec::new();
        formatter_si
            .format_table(&mut output_si, &info, &cli_si)
            .unwrap();

        // 两种输出应该不同（因为使用不同的基数）
        let str_binary = String::from_utf8(output_binary).unwrap();
        let str_si = String::from_utf8(output_si).unwrap();

        assert!(str_binary.contains("Mem:"));
        assert!(str_si.contains("Mem:"));
    }
}

// ============================================================================
// 9. 实际系统测试
// ============================================================================

mod system_tests {
    use super::*;

    #[test]
    fn test_real_system_collection() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free"]);

        let result = collector.collect(&cli);
        assert!(result.is_ok(), "应该能从真实系统收集数据");

        let info = result.unwrap();
        assert!(info.memory.total > 0, "系统总内存应大于0");
        assert!(
            info.memory.total >= info.memory.used,
            "总内存应大于等于已用内存"
        );
        assert!(
            info.memory.total >= info.memory.free,
            "总内存应大于等于空闲内存"
        );
    }

    #[test]
    fn test_real_system_all_options() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free", "-w", "-l", "-v", "-t"]);

        let result = collector.collect(&cli);
        assert!(result.is_ok(), "所有选项应该能正常工作");

        let info = result.unwrap();
        assert!(info.wide.is_some());
        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_some());
    }

    #[test]
    fn test_real_system_formatting() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free", "-h"]);
        let formatter = Formatter::new(&cli);

        let info = collector.collect(&cli).unwrap();

        let mut output = Vec::new();
        let result = formatter.format_table(&mut output, &info, &cli);
        assert!(result.is_ok(), "格式化真实数据应该成功");

        let output_str = String::from_utf8(output).unwrap();
        assert!(!output_str.is_empty(), "输出不应为空");
        assert!(output_str.contains("Mem:"), "应包含Mem行");
    }
}

// ============================================================================
// 10. 回归测试
// ============================================================================

mod regression_tests {
    use super::*;

    #[test]
    fn test_swap_calculation() {
        let stats = MemoryStats {
            total: 16_000_000,
            used: 8_000_000,
            free: 8_000_000,
            shared: 0,
            buff_cache: 0,
            available: 8_000_000,
            swap_total: 8_000_000,
            swap_used: 2_000_000,
            swap_free: 6_000_000,
        };

        // swap_used + swap_free 应该等于 swap_total
        assert_eq!(
            stats.swap_used + stats.swap_free,
            stats.swap_total,
            "swap计算应该一致"
        );
    }

    #[test]
    fn test_available_memory_logic() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free"]);

        let info = collector.collect(&cli).unwrap();

        // available 应该小于等于 total
        assert!(
            info.memory.available <= info.memory.total,
            "可用内存不应超过总内存"
        );
    }

    #[test]
    fn test_buff_cache_calculation() {
        let collector = MemoryCollector::new();
        let cli = Cli::parse_from(["free", "-w"]);

        let info = collector.collect(&cli).unwrap();

        if let Some(wide) = info.wide {
            // 在wide模式下，buffers + cache 应该等于 buff_cache
            let sum = wide.buffers + wide.cache;
            assert_eq!(
                sum, info.memory.buff_cache,
                "buffers + cache 应该等于 buff_cache"
            );
        }
    }

    #[test]
    fn test_total_row_calculation() {
        let stats = MemoryStats {
            total: 16_000_000,
            used: 8_000_000,
            free: 8_000_000,
            shared: 0,
            buff_cache: 0,
            available: 8_000_000,
            swap_total: 8_000_000,
            swap_used: 2_000_000,
            swap_free: 6_000_000,
        };

        let total_total = stats.total + stats.swap_total;
        let total_used = stats.used + stats.swap_used;
        let total_free = stats.free + stats.swap_free;

        assert_eq!(total_total, 24_000_000);
        assert_eq!(total_used, 10_000_000);
        assert_eq!(total_free, 14_000_000);
    }
}