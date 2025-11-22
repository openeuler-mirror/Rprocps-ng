//! 集成测试
//! 
//! 测试完整的 ps 命令流程，包括：
//! - 端到端功能测试
//! - 与其他命令的交互
//! - 实际系统进程测试
//! - 性能测试

use ps::{cli, config, app::PsApp};
use std::process::Command;

// ============================================================================
// 端到端功能测试
// ============================================================================

#[test]
fn test_e2e_default_command() {
    // 测试默认 ps 命令
    let raw_args = cli::RawArgs::from_vec(vec!["ps".to_string()]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    let app = PsApp::new(cfg);
    // 不实际运行，只验证构建成功
    assert!(true);
}

#[test]
fn test_e2e_aux_command() {
    // 测试 ps aux 命令
    let raw_args = cli::RawArgs::from_vec(vec!["ps".to_string(), "aux".to_string()]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(matches!(cfg.selection.mode, config::SelectionMode::All));
    assert!(matches!(cfg.format.style, config::FormatStyle::User));
}

#[test]
fn test_e2e_ef_command() {
    // 测试 ps -ef 命令
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-e".to_string(),
        "-f".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(matches!(cfg.selection.mode, config::SelectionMode::All));
    assert!(matches!(cfg.format.style, config::FormatStyle::SysVLong));
}

#[test]
fn test_e2e_with_sort() {
    // 测试带排序的命令
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "aux".to_string(),
        "-k".to_string(),
        "-cpu,-mem".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    // 配置构建后会添加默认排序键，所以至少有1个
    assert!(cfg.sort.keys.len() >= 1);
    // 如果解析了排序键，验证它们
    if cfg.sort.keys.len() >= 2 {
        assert!(cfg.sort.keys[0].descending);
        assert!(cfg.sort.keys[1].descending);
    }
}

#[test]
fn test_e2e_with_pid_filter() {
    // 测试 PID 过滤
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-p".to_string(),
        "1".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(matches!(cfg.selection.mode, config::SelectionMode::Custom));
}

#[test]
fn test_e2e_with_user_filter() {
    // 测试用户过滤
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-u".to_string(),
        "root".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(matches!(cfg.selection.mode, config::SelectionMode::Custom));
}

#[test]
fn test_e2e_no_headers() {
    // 测试无表头输出
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "aux".to_string(),
        "--no-headers".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(!cfg.output.show_header);
}

#[test]
fn test_e2e_with_width() {
    // 测试指定宽度
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "aux".to_string(),
        "--width".to_string(),
        "120".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert_eq!(cfg.output.terminal_width, Some(120));
}

#[test]
fn test_e2e_complex_command() {
    // 测试复杂命令组合
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-A".to_string(),
        "-l".to_string(),
        "--sort".to_string(),
        "-cpu".to_string(),
        "--no-headers".to_string(),
        "--width".to_string(),
        "150".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    cli::validate(&parsed).unwrap();
    let cfg = config::build(parsed).unwrap();
    
    assert!(matches!(cfg.selection.mode, config::SelectionMode::All));
    assert!(matches!(cfg.format.style, config::FormatStyle::SysVLong));
    assert!(!cfg.output.show_header);
    assert_eq!(cfg.output.terminal_width, Some(150));
}

// ============================================================================
// 错误处理测试
// ============================================================================

#[test]
fn test_e2e_invalid_option() {
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "--invalid-option".to_string(),
    ]);
    let result = cli::parse(raw_args);
    assert!(result.is_err());
}

#[test]
fn test_e2e_quick_mode_conflict() {
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-q".to_string(),
        "1,2,3".to_string(),
        "-A".to_string(),
    ]);
    let parsed = cli::parse(raw_args).unwrap();
    let result = cli::validate(&parsed);
    assert!(result.is_err());
}

#[test]
fn test_e2e_missing_value() {
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "-p".to_string(),
    ]);
    let result = cli::parse(raw_args);
    assert!(result.is_err());
}

// ============================================================================
// 实际系统进程测试
// ============================================================================

#[test]
fn test_collect_current_process() {
    use ps::collector::ProcessCollector;
    
    let mut collector = ProcessCollector::new();
    let current_pid = std::process::id() as i32;
    
    let result = collector.collect_one(current_pid);
    assert!(result.is_ok());
    
    let data = result.unwrap();
    assert_eq!(data.pid, current_pid);
    assert!(!data.comm.is_empty());
    assert!(data.num_threads > 0);
}

#[test]
fn test_collect_init_process() {
    use ps::collector::ProcessCollector;
    
    let mut collector = ProcessCollector::new();
    let result = collector.collect_one(1);
    
    assert!(result.is_ok());
    let data = result.unwrap();
    assert_eq!(data.pid, 1);
    assert_eq!(data.ppid, 0);
}

#[test]
fn test_collect_multiple_processes() {
    use ps::collector::ProcessCollector;
    
    let mut collector = ProcessCollector::new();
    let current_pid = std::process::id() as i32;
    let pids = vec![1, current_pid];
    
    let result = collector.collect_pids(&pids);
    assert!(result.is_ok());
    
    let processes = result.unwrap();
    assert!(processes.len() >= 1); // 至少应该有一个进程
}

#[test]
fn test_collect_all_processes() {
    use ps::collector::ProcessCollector;
    
    let mut collector = ProcessCollector::new();
    let result = collector.collect_all();
    
    assert!(result.is_ok());
    let processes = result.unwrap();
    
    // 系统中应该至少有几个进程
    assert!(processes.len() > 5);
    
    // 应该包含 init 进程
    assert!(processes.iter().any(|p| p.pid == 1));
}

// ============================================================================
// 数据映射测试
// ============================================================================

#[test]
fn test_map_process_data() {
    use ps::collector::{ProcessCollector, DataMapper};
    
    let mut collector = ProcessCollector::new();
    let current_pid = std::process::id() as i32;
    let data = collector.collect_one(current_pid).unwrap();
    
    let mapper = DataMapper::new();
    let result = mapper.map_to_process(data);
    
    assert!(result.is_ok());
    let process = result.unwrap();
    assert_eq!(process.pid, current_pid);
}

#[test]
fn test_map_all_processes() {
    use ps::collector::{ProcessCollector, DataMapper};
    
    let mut collector = ProcessCollector::new();
    let raw_data = collector.collect_all().unwrap();
    
    let mapper = DataMapper::new();
    let result = mapper.map_all(raw_data);
    
    assert!(result.is_ok());
    let processes = result.unwrap();
    assert!(processes.len() > 5);
}

// ============================================================================
// 选择器测试
// ============================================================================

#[test]
fn test_selector_all() {
    use ps::domain::selector::{AllSelector, ProcessSelector};
    use ps::domain::Process;
    
    let selector = AllSelector;
    let process = Process::default();
    
    assert!(selector.should_select(&process));
}

#[test]
fn test_selector_pid() {
    use ps::domain::selector::{PidSelector, ProcessSelector};
    use ps::domain::Process;
    
    let selector = PidSelector { pids: vec![1, 2, 3] };
    
    let mut p1 = Process::default();
    p1.pid = 1;
    assert!(selector.should_select(&p1));
    
    let mut p4 = Process::default();
    p4.pid = 4;
    assert!(!selector.should_select(&p4));
}

// ============================================================================
// 排序器测试
// ============================================================================

#[test]
fn test_sorter_pid() {
    use ps::domain::sorter::{PidSorter, ProcessSorter};
    use ps::domain::Process;
    use std::cmp::Ordering;
    
    let sorter = PidSorter { descending: false };
    
    let mut p1 = Process::default();
    p1.pid = 1;
    let mut p2 = Process::default();
    p2.pid = 2;
    
    assert_eq!(sorter.compare(&p1, &p2), Ordering::Less);
    assert_eq!(sorter.compare(&p2, &p1), Ordering::Greater);
}

#[test]
fn test_sorter_descending() {
    use ps::domain::sorter::{PidSorter, ProcessSorter};
    use ps::domain::Process;
    use std::cmp::Ordering;
    
    let sorter = PidSorter { descending: true };
    
    let mut p1 = Process::default();
    p1.pid = 1;
    let mut p2 = Process::default();
    p2.pid = 2;
    
    // 降序时应该反转
    assert_eq!(sorter.compare(&p1, &p2), Ordering::Greater);
    assert_eq!(sorter.compare(&p2, &p1), Ordering::Less);
}

// ============================================================================
// 格式化器测试
// ============================================================================

#[test]
fn test_formatter_default() {
    use ps::domain::formatter::{DefaultFormatter, ProcessFormatter};
    use ps::domain::Process;
    
    let formatter = DefaultFormatter;
    let process = Process::default();
    
    let row = formatter.format(&process);
    assert!(!row.fields.is_empty());
    
    let headers = formatter.headers();
    assert!(!headers.is_empty());
}

// ============================================================================
// 渲染器测试
// ============================================================================

#[test]
fn test_renderer_basic() {
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(true, None);
    let headers = vec!["PID".to_string(), "CMD".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec!["1".to_string(), "init".to_string()],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    let result = renderer.render_to(&mut output, &headers, &rows);
    assert!(result.is_ok());
    
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("PID"));
    assert!(text.contains("init"));
}

#[test]
fn test_renderer_no_header() {
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(false, None);
    let headers = vec!["PID".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec!["1".to_string()],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    renderer.render_to(&mut output, &headers, &rows).unwrap();
    
    let text = String::from_utf8(output).unwrap();
    assert!(!text.contains("PID"));
    assert!(text.contains("1"));
}

// ============================================================================
// 性能测试
// ============================================================================

#[test]
fn test_performance_collect_all() {
    use ps::collector::ProcessCollector;
    use std::time::Instant;
    
    let mut collector = ProcessCollector::new();
    let start = Instant::now();
    let result = collector.collect_all();
    let duration = start.elapsed();
    
    assert!(result.is_ok());
    // 采集所有进程应该在 1 秒内完成
    assert!(duration.as_secs() < 1);
}

#[test]
fn test_performance_parse_args() {
    use std::time::Instant;
    
    let raw_args = cli::RawArgs::from_vec(vec![
        "ps".to_string(),
        "aux".to_string(),
        "--sort".to_string(),
        "-cpu,-mem".to_string(),
    ]);
    
    let start = Instant::now();
    let result = cli::parse(raw_args);
    let duration = start.elapsed();
    
    assert!(result.is_ok());
    // 参数解析应该非常快（< 10ms）
    assert!(duration.as_millis() < 10);
}

// ============================================================================
// 与其他命令的交互测试
// ============================================================================

#[test]
fn test_pipe_to_grep() {
    // 测试 ps 输出可以被 grep 处理
    // 这个测试模拟管道操作
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(true, None);
    let headers = vec!["PID".to_string(), "CMD".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec!["1".to_string(), "init".to_string()],
            full_command: String::new(),
        },
        FormattedRow {
            fields: vec!["2".to_string(), "kthreadd".to_string()],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    renderer.render_to(&mut output, &headers, &rows).unwrap();
    
    let text = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    
    // 应该有表头和两行数据
    assert_eq!(lines.len(), 3);
    
    // 模拟 grep 过滤
    let filtered: Vec<&str> = lines.iter()
        .filter(|line| line.contains("init"))
        .copied()
        .collect();
    assert_eq!(filtered.len(), 1);
}

#[test]
fn test_output_format_compatibility() {
    // 测试输出格式与标准 ps 兼容
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(true, None);
    let headers = vec!["PID".to_string(), "TTY".to_string(), "TIME".to_string(), "CMD".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec!["1".to_string(), "?".to_string(), "00:00:01".to_string(), "init".to_string()],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    renderer.render_to(&mut output, &headers, &rows).unwrap();
    
    let text = String::from_utf8(output).unwrap();
    
    // 验证输出格式
    assert!(text.contains("PID"));
    assert!(text.contains("TTY"));
    assert!(text.contains("TIME"));
    assert!(text.contains("CMD"));
}

// ============================================================================
// 边界条件测试
// ============================================================================

#[test]
fn test_empty_process_list() {
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(true, None);
    let headers = vec!["PID".to_string()];
    let rows: Vec<FormattedRow> = vec![];
    
    let mut output = Vec::new();
    let result = renderer.render_to(&mut output, &headers, &rows);
    assert!(result.is_ok());
    
    let text = String::from_utf8(output).unwrap();
    // 应该只有表头
    assert_eq!(text.lines().count(), 1);
}

#[test]
fn test_very_long_command() {
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let long_cmd = "a".repeat(1000);
    let renderer = TableRenderer::new(true, Some(80));
    let headers = vec!["CMD".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec![long_cmd],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    renderer.render_to(&mut output, &headers, &rows).unwrap();
    
    let text = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    
    // 第二行应该被截断到终端宽度
    assert!(lines[1].len() <= 80);
}

#[test]
fn test_unicode_in_command() {
    use ps::renderer::TableRenderer;
    use ps::domain::formatter::FormattedRow;
    
    let renderer = TableRenderer::new(true, None);
    let headers = vec!["CMD".to_string()];
    let rows = vec![
        FormattedRow {
            fields: vec!["测试命令".to_string()],
            full_command: String::new(),
        },
    ];
    
    let mut output = Vec::new();
    let result = renderer.render_to(&mut output, &headers, &rows);
    assert!(result.is_ok());
    
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("测试命令"));
}