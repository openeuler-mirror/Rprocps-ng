//! 配置构建器
//!
//! 负责将解析后的 CLI 参数转换为结构化的配置对象。
//! 这一层处理默认值、优先级和配置验证。

use super::{ConfigError, PsConfig, SelectionConfig, FormatConfig, SortConfig, OutputConfig};
use super::{SelectionMode, FormatStyle, SortSpec, SortField};
use crate::cli::{ParsedArgs, ThreadsFormat};

/// 从解析后的参数构建配置
///
/// # 参数
/// * `args` - 解析后的命令行参数
///
/// # 返回
/// * `Ok(PsConfig)` - 构建成功的配置
/// * `Err(ConfigError)` - 配置构建失败
///
/// # 示例
/// ```ignore
/// let args = parser::parse(raw_args)?;
/// let config = builder::build(args)?;
/// ```
pub fn build(args: ParsedArgs) -> Result<PsConfig, ConfigError> {
    Ok(PsConfig {
        selection: build_selection(&args)?,
        format: build_format(&args)?,
        sort: build_sort(&args)?,
        output: build_output(&args)?,
    })
}

/// 构建选择配置
///
/// 优先级（从高到低）：
/// 1. quick-pid 模式（-q, --quick-pid）
/// 2. 显式选择器（-p, -u, -g 等）
/// 3. 全局选择器（-A, -e, -a, -d）
/// 4. BSD 标志（a, x, r）
/// 5. 默认：当前 TTY
fn build_selection(args: &ParsedArgs) -> Result<SelectionConfig, ConfigError> {
    let sel = &args.selection;
    
    // 1. Quick-pid 模式优先级最高
    if !sel.quick_pids.is_empty() {
        return Ok(SelectionConfig {
            mode: SelectionMode::Quick(sel.quick_pids.clone()),
            negate: false, // quick 模式不支持 negate
        });
    }
    
    // 2. 检查是否有显式选择器
    let has_explicit_selectors = !sel.pids.is_empty()
        || !sel.ppids.is_empty()
        || !sel.sids.is_empty()
        || !sel.ttys.is_empty()
        || !sel.users.is_empty()
        || !sel.real_users.is_empty()
        || !sel.groups.is_empty()
        || !sel.real_groups.is_empty()
        || !sel.commands.is_empty();
    
    if has_explicit_selectors {
        return Ok(SelectionConfig {
            mode: SelectionMode::Custom,
            negate: sel.deselect,
        });
    }
    
    // 3. 全局选择器
    let mode = if sel.all {
        SelectionMode::All
    } else if sel.all_with_tty {
        SelectionMode::AllWithTty
    } else if sel.all_no_leaders {
        SelectionMode::AllNoLeaders
    } else if sel.bsd_flags.x {
        // BSD 'x' 标志：所有进程
        SelectionMode::All
    } else if sel.bsd_flags.a {
        // BSD 'a' 标志：所有有 TTY 的进程
        SelectionMode::AllWithTty
    } else {
        // 默认：当前 TTY
        SelectionMode::CurrentTty
    };
    
    Ok(SelectionConfig {
        mode,
        negate: sel.deselect,
    })
}

/// 构建格式配置
///
/// 格式优先级（从高到低）：
/// 1. 自定义格式（-o, --format）
/// 2. 特殊格式（-j jobs, -s signal, -v vm）
/// 3. 长格式（-l, -f, -F）
/// 4. 用户导向格式（-u）
/// 5. BSD 风格格式（根据 bsd_personality）
/// 6. 默认格式
fn build_format(args: &ParsedArgs) -> Result<FormatConfig, ConfigError> {
    let fmt = &args.format;
    
    // 1. 自定义格式优先级最高
    if fmt.custom_format.is_some() {
        return Ok(FormatConfig {
            style: FormatStyle::Custom,
            show_threads: fmt.threads != ThreadsFormat::None,
        });
    }
    
    // 2. 特殊格式
    let style = if fmt.jobs {
        FormatStyle::Jobs
    } else if fmt.user_oriented {
        FormatStyle::User
    } else if fmt.long || fmt.full || fmt.extra_full {
        // 长格式：根据 personality 决定
        if fmt.bsd_personality {
            FormatStyle::BsdLong
        } else {
            FormatStyle::SysVLong
        }
    } else if fmt.bsd_personality {
        // BSD 短格式
        FormatStyle::BsdShort
    } else {
        // 默认格式
        FormatStyle::Default
    };
    
    Ok(FormatConfig {
        style,
        show_threads: fmt.threads != ThreadsFormat::None,
    })
}

/// 构建排序配置
///
/// 将 CLI 的排序键转换为配置的排序规格。
/// 支持多个排序键，按优先级排序。
fn build_sort(args: &ParsedArgs) -> Result<SortConfig, ConfigError> {
    let mut specs = Vec::new();
    
    for key in &args.sort.keys {
        let field = parse_sort_field(&key.field)?;
        specs.push(SortSpec {
            field,
            descending: key.descending,
        });
    }
    
    // 如果没有指定排序，使用默认排序（按 PID 升序）
    if specs.is_empty() {
        specs.push(SortSpec {
            field: SortField::Pid,
            descending: false,
        });
    }
    
    Ok(SortConfig { keys: specs })
}

/// 解析排序字段
///
/// 支持的字段名：
/// - pid, ppid, cpu, mem, time, cmd, user
/// - 其他字段名作为自定义字段
fn parse_sort_field(field: &str) -> Result<SortField, ConfigError> {
    let field_lower = field.to_lowercase();
    
    let sort_field = match field_lower.as_str() {
        "pid" => SortField::Pid,
        "ppid" => SortField::Ppid,
        "cpu" | "%cpu" | "pcpu" => SortField::Cpu,
        "mem" | "%mem" | "pmem" | "rss" => SortField::Memory,
        "time" | "cputime" => SortField::Time,
        "cmd" | "command" | "comm" => SortField::Command,
        "user" | "uid" | "euser" | "ruser" => SortField::User,
        _ => SortField::Custom(field.to_string()),
    };
    
    Ok(sort_field)
}

/// 构建输出配置
///
/// 处理输出相关的选项，如表头、宽度等。
fn build_output(args: &ParsedArgs) -> Result<OutputConfig, ConfigError> {
    // 终端宽度优先级：--width > --cols > 自动检测
    let terminal_width = args.output.width
        .or(args.output.columns)
        .or_else(|| {
            // 尝试从终端获取宽度
            terminal_size::terminal_size()
                .map(|(w, _)| w.0 as usize)
        });
    
    Ok(OutputConfig {
        show_header: !args.output.no_header,
        terminal_width,
        truncate_command: true, // 默认截断命令
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{SelectionArgs, FormatArgs, SortArgs, OutputArgs, BsdFlags, SortKey};
    
    /// 创建默认的测试参数
    fn default_args() -> ParsedArgs {
        ParsedArgs::default()
    }
    
    #[test]
    fn test_build_default_config() {
        let args = default_args();
        let config = build(args).unwrap();
        
        assert!(matches!(config.selection.mode, SelectionMode::CurrentTty));
        assert!(!config.selection.negate);
        assert!(matches!(config.format.style, FormatStyle::Default));
        assert!(!config.format.show_threads);
        assert_eq!(config.sort.keys.len(), 1); // 默认按 PID 排序
        assert!(config.output.show_header);
    }
    
    #[test]
    fn test_build_selection_quick_mode() {
        let mut args = default_args();
        args.selection.quick_pids = vec![1, 2, 3];
        
        let config = build(args).unwrap();
        
        match config.selection.mode {
            SelectionMode::Quick(pids) => {
                assert_eq!(pids, vec![1, 2, 3]);
            }
            _ => panic!("Expected Quick mode"),
        }
    }
    
    #[test]
    fn test_build_selection_all() {
        let mut args = default_args();
        args.selection.all = true;
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.selection.mode, SelectionMode::All));
    }
    
    #[test]
    fn test_build_selection_bsd_x_flag() {
        let mut args = default_args();
        args.selection.bsd_flags.x = true;
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.selection.mode, SelectionMode::All));
    }
    
    #[test]
    fn test_build_selection_custom() {
        let mut args = default_args();
        args.selection.pids = vec![100, 200];
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.selection.mode, SelectionMode::Custom));
    }
    
    #[test]
    fn test_build_format_long() {
        let mut args = default_args();
        args.format.long = true;
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.format.style, FormatStyle::SysVLong));
    }
    
    #[test]
    fn test_build_format_bsd_long() {
        let mut args = default_args();
        args.format.long = true;
        args.format.bsd_personality = true;
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.format.style, FormatStyle::BsdLong));
    }
    
    #[test]
    fn test_build_format_user() {
        let mut args = default_args();
        args.format.user_oriented = true;
        
        let config = build(args).unwrap();
        
        assert!(matches!(config.format.style, FormatStyle::User));
    }
    
    #[test]
    fn test_build_format_threads() {
        let mut args = default_args();
        args.format.threads = ThreadsFormat::ShowLwp;
        
        let config = build(args).unwrap();
        
        assert!(config.format.show_threads);
    }
    
    #[test]
    fn test_build_sort_single_key() {
        let mut args = default_args();
        args.sort.keys = vec![
            SortKey::new("cpu".to_string(), true),
        ];
        
        let config = build(args).unwrap();
        
        assert_eq!(config.sort.keys.len(), 1);
        assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
        assert!(config.sort.keys[0].descending);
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
        assert!(matches!(config.sort.keys[0].field, SortField::Cpu));
        assert!(matches!(config.sort.keys[1].field, SortField::Memory));
        assert!(matches!(config.sort.keys[2].field, SortField::Pid));
    }
    
    #[test]
    fn test_parse_sort_field_aliases() {
        assert!(matches!(parse_sort_field("cpu").unwrap(), SortField::Cpu));
        assert!(matches!(parse_sort_field("%cpu").unwrap(), SortField::Cpu));
        assert!(matches!(parse_sort_field("pcpu").unwrap(), SortField::Cpu));
        
        assert!(matches!(parse_sort_field("mem").unwrap(), SortField::Memory));
        assert!(matches!(parse_sort_field("%mem").unwrap(), SortField::Memory));
        assert!(matches!(parse_sort_field("rss").unwrap(), SortField::Memory));
    }
    
    #[test]
    fn test_build_output_no_header() {
        let mut args = default_args();
        args.output.no_header = true;
        
        let config = build(args).unwrap();
        
        assert!(!config.output.show_header);
    }
    
    #[test]
    fn test_build_output_width() {
        let mut args = default_args();
        args.output.width = Some(120);
        
        let config = build(args).unwrap();
        
        assert_eq!(config.output.terminal_width, Some(120));
    }
}