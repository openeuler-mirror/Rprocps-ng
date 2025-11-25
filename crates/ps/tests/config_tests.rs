//! Config 层扩展测试
//! 
//! 覆盖配置构建的各种场景，包括：
//! - 正常功能测试
//! - 边界值测试
//! - 优先级测试
//! - 配置组合测试

use ps::cli::{ParsedArgs, SelectionArgs, FormatArgs, SortArgs, OutputArgs, BsdFlags, SortKey, ThreadsFormat};
use ps::config::{build, SelectionMode, FormatStyle, SortField};

// ============================================================================
// 辅助函数
// ============================================================================

fn default_args() -> ParsedArgs {
    ParsedArgs::default()
}

// ============================================================================
// 选择配置测试
// ============================================================================

#[test]
fn test_build_selection_default() {
    let args = default_args();
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::CurrentTty));
    assert!(!config.selection.negate);
}

#[test]
fn test_build_selection_quick_mode_priority() {
    let mut args = default_args();
    args.selection.quick_pids = vec![1, 2, 3];
    args.selection.all = true; // 应该被 quick 模式覆盖
    
    let config = build(args).unwrap();
    match config.selection.mode {
        SelectionMode::Quick(pids) => assert_eq!(pids, vec![1, 2, 3]),
        _ => panic!("Expected Quick mode"),
    }
}

#[test]
fn test_build_selection_all_modes() {
    // -A 模式
    let mut args = default_args();
    args.selection.all = true;
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::All));
    
    // -a 模式
    let mut args = default_args();
    args.selection.all_with_tty = true;
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::AllWithTty));
    
    // -d 模式
    let mut args = default_args();
    args.selection.all_no_leaders = true;
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::AllNoLeaders));
}

#[test]
fn test_build_selection_bsd_flags() {
    // BSD 'x' 标志
    let mut args = default_args();
    args.selection.bsd_flags.x = true;
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::All));
    
    // BSD 'a' 标志
    let mut args = default_args();
    args.selection.bsd_flags.a = true;
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::AllWithTty));
}

#[test]
fn test_build_selection_custom_with_pids() {
    let mut args = default_args();
    args.selection.pids = vec![100, 200, 300];
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::Custom));
}

#[test]
fn test_build_selection_custom_with_users() {
    let mut args = default_args();
    args.selection.users = vec!["root".to_string(), "user1".to_string()];
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::Custom));
}

#[test]
fn test_build_selection_custom_with_multiple_criteria() {
    let mut args = default_args();
    args.selection.pids = vec![1, 2];
    args.selection.users = vec!["root".to_string()];
    args.selection.ttys = vec!["tty1".to_string()];
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::Custom));
}

#[test]
fn test_build_selection_with_negate() {
    let mut args = default_args();
    args.selection.pids = vec![1, 2, 3];
    args.selection.deselect = true;
    
    let config = build(args).unwrap();
    assert!(config.selection.negate);
}

#[test]
fn test_build_selection_priority_order() {
    // Quick 模式应该覆盖其他所有选择
    let mut args = default_args();
    args.selection.quick_pids = vec![1];
    args.selection.all = true;
    args.selection.pids = vec![2];
    args.selection.users = vec!["root".to_string()];
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::Quick(_)));
}

// ============================================================================
// 格式配置测试
// ============================================================================

#[test]
fn test_build_format_default() {
    let args = default_args();
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::Default));
    assert!(!config.format.show_threads);
}

#[test]
fn test_build_format_custom_priority() {
    let mut args = default_args();
    args.format.custom_format = Some("pid,comm".to_string());
    args.format.long = true; // 应该被自定义格式覆盖
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::Custom));
}

#[test]
fn test_build_format_jobs() {
    let mut args = default_args();
    args.format.jobs = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::Jobs));
}

#[test]
fn test_build_format_user_oriented() {
    let mut args = default_args();
    args.format.user_oriented = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::User));
}

#[test]
fn test_build_format_long_sysv() {
    let mut args = default_args();
    args.format.long = true;
    args.format.bsd_personality = false;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::SysVLong));
}

#[test]
fn test_build_format_long_bsd() {
    let mut args = default_args();
    args.format.long = true;
    args.format.bsd_personality = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::BsdLong));
}

#[test]
fn test_build_format_full() {
    let mut args = default_args();
    args.format.full = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::SysVLong));
}

#[test]
fn test_build_format_extra_full() {
    let mut args = default_args();
    args.format.extra_full = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::SysVLong));
}

#[test]
fn test_build_format_bsd_short() {
    let mut args = default_args();
    args.format.bsd_personality = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::BsdShort));
}

#[test]
fn test_build_format_with_threads() {
    let mut args = default_args();
    args.format.threads = ThreadsFormat::ShowLwp;
    
    let config = build(args).unwrap();
    assert!(config.format.show_threads);
    
    let mut args = default_args();
    args.format.threads = ThreadsFormat::ShowThreads;
    let config = build(args).unwrap();
    assert!(config.format.show_threads);
    
    let mut args = default_args();
    args.format.threads = ThreadsFormat::ShowSpid;
    let config = build(args).unwrap();
    assert!(config.format.show_threads);
}

#[test]
fn test_build_format_priority_order() {
    // 自定义格式 > 特殊格式 > 长格式
    let mut args = default_args();
    args.format.custom_format = Some("pid".to_string());
    args.format.jobs = true;
    args.format.long = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.format.style, FormatStyle::Custom));
}

// ============================================================================
// 排序配置测试
// ============================================================================

#[test]
fn test_build_sort_default() {
    let args = default_args();
    let config = build(args).unwrap();
    
    // 默认应该有一个排序键（PID）
    assert_eq!(config.sort.keys.len(), 1);
    assert!(matches!(config.sort.keys[0].field, SortField::Pid));
    assert!(!config.sort.keys[0].descending);
}

#[test]
fn test_build_sort_single_key() {
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("cpu".to_string(), false)];
    
    let config = build(args).unwrap();
    assert_eq!(config.sort.keys.len(), 1);
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
}

#[test]
fn test_build_sort_multiple_keys() {
    let mut args = default_args();
    args.sort.keys = vec![
        SortKey::new("cpu".to_string(), true),
        SortKey::new("mem".to_string(), true),
        SortKey::new("pid".to_string(), false),
    ];
    
    let config = build(args).unwrap();
    assert_eq!(config.sort.keys.len(), 3);
    assert!(config.sort.keys[0].descending);
    assert!(config.sort.keys[1].descending);
    assert!(!config.sort.keys[2].descending);
}

#[test]
fn test_build_sort_field_aliases() {
    // CPU 别名
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("cpu".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
    
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("%cpu".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
    
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("pcpu".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
    
    // 内存别名
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("mem".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Memory));
    
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("%mem".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Memory));
    
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("rss".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Memory));
}

#[test]
fn test_build_sort_all_standard_fields() {
    // PID
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("pid".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Pid));
    
    // PPID
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("ppid".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Ppid));
    
    // CPU
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("cpu".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
    
    // Memory
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("mem".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Memory));
    
    // Time
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("time".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Time));
    
    // Command
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("cmd".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Command));
    
    // User
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("user".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::User));
}

#[test]
fn test_build_sort_custom_field() {
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("custom_field".to_string(), false)];
    
    let config = build(args).unwrap();
    match &config.sort.keys[0].field {
        SortField::Custom(name) => assert_eq!(name, "custom_field"),
        _ => panic!("Expected Custom field"),
    }
}

#[test]
fn test_build_sort_case_insensitive() {
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("CPU".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
    
    let mut args = default_args();
    args.sort.keys = vec![SortKey::new("PID".to_string(), false)];
    let config = build(args).unwrap();
    assert!(matches!(config.sort.keys[0].field, SortField::Pid));
}

// ============================================================================
// 输出配置测试
// ============================================================================

#[test]
fn test_build_output_default() {
    let args = default_args();
    let config = build(args).unwrap();
    
    assert!(config.output.show_header);
    assert!(config.output.truncate_command);
}

#[test]
fn test_build_output_no_header() {
    let mut args = default_args();
    args.output.no_header = true;
    
    let config = build(args).unwrap();
    assert!(!config.output.show_header);
}

#[test]
fn test_build_output_width_priority() {
    // --width 优先于 --cols
    let mut args = default_args();
    args.output.width = Some(120);
    args.output.columns = Some(80);
    
    let config = build(args).unwrap();
    assert_eq!(config.output.terminal_width, Some(120));
}

#[test]
fn test_build_output_columns() {
    let mut args = default_args();
    args.output.columns = Some(100);
    
    let config = build(args).unwrap();
    assert_eq!(config.output.terminal_width, Some(100));
}

#[test]
fn test_build_output_width_zero() {
    let mut args = default_args();
    args.output.width = Some(0);
    
    let config = build(args).unwrap();
    assert_eq!(config.output.terminal_width, Some(0));
}

#[test]
fn test_build_output_width_very_large() {
    let mut args = default_args();
    args.output.width = Some(10000);
    
    let config = build(args).unwrap();
    assert_eq!(config.output.terminal_width, Some(10000));
}

// ============================================================================
// 配置组合测试
// ============================================================================

#[test]
fn test_build_complex_config_1() {
    // ps aux --sort=-cpu --no-headers
    let mut args = default_args();
    args.selection.bsd_flags.a = true;
    args.selection.bsd_flags.x = true;
    args.format.user_oriented = true;
    args.sort.keys = vec![SortKey::new("cpu".to_string(), true)];
    args.output.no_header = true;
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::All));
    assert!(matches!(config.format.style, FormatStyle::User));
    assert!(config.sort.keys[0].descending);
    assert!(!config.output.show_header);
}

#[test]
fn test_build_complex_config_2() {
    // ps -ef -L --sort=pid,ppid
    let mut args = default_args();
    args.selection.all = true;
    args.format.full = true;
    args.format.threads = ThreadsFormat::ShowLwp;
    args.sort.keys = vec![
        SortKey::new("pid".to_string(), false),
        SortKey::new("ppid".to_string(), false),
    ];
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::All));
    assert!(matches!(config.format.style, FormatStyle::SysVLong));
    assert!(config.format.show_threads);
    assert_eq!(config.sort.keys.len(), 2);
}

#[test]
fn test_build_complex_config_3() {
    // ps -p 1,2,3 -u root -l --width 120
    let mut args = default_args();
    args.selection.pids = vec![1, 2, 3];
    args.selection.users = vec!["root".to_string()];
    args.format.long = true;
    args.output.width = Some(120);
    
    let config = build(args).unwrap();
    assert!(matches!(config.selection.mode, SelectionMode::Custom));
    assert!(matches!(config.format.style, FormatStyle::SysVLong));
    assert_eq!(config.output.terminal_width, Some(120));
}

// ============================================================================
// 边界值和特殊情况测试
// ============================================================================

#[test]
fn test_build_empty_selection() {
    let args = default_args();
    let config = build(args).unwrap();
    // 应该回退到默认的 CurrentTty 模式
    assert!(matches!(config.selection.mode, SelectionMode::CurrentTty));
}

#[test]
fn test_build_many_sort_keys() {
    let mut args = default_args();
    args.sort.keys = (0..20)
        .map(|i| SortKey::new(format!("field{}", i), i % 2 == 0))
        .collect();
    
    let config = build(args).unwrap();
    assert_eq!(config.sort.keys.len(), 20);
}

#[test]
fn test_build_all_format_flags() {
    let mut args = default_args();
    args.format.long = true;
    args.format.full = true;
    args.format.extra_full = true;
    args.format.user_oriented = true;
    args.format.jobs = true;
    
    // 应该根据优先级选择一个
    let config = build(args).unwrap();
    // jobs 优先级最高
    assert!(matches!(config.format.style, FormatStyle::Jobs));
}

#[test]
fn test_build_conflicting_selections() {
    let mut args = default_args();
    args.selection.all = true;
    args.selection.all_with_tty = true;
    args.selection.all_no_leaders = true;
    
    // 应该根据优先级选择一个
    let config = build(args).unwrap();
    // all 优先级最高
    assert!(matches!(config.selection.mode, SelectionMode::All));
}

#[test]
fn test_build_with_all_thread_formats() {
    for thread_format in [ThreadsFormat::ShowLwp, ThreadsFormat::ShowThreads, ThreadsFormat::ShowSpid] {
        let mut args = default_args();
        args.format.threads = thread_format;
        
        let config = build(args).unwrap();
        assert!(config.format.show_threads);
    }
}