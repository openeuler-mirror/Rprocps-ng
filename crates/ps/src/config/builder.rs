//! 配置构建器

use super::{ConfigError, PsConfig, SelectionConfig, FormatConfig, SortConfig, OutputConfig};
use super::{SelectionMode, FormatStyle};
use crate::cli::ParsedArgs;

/// 从解析后的参数构建配置
pub fn build(args: ParsedArgs) -> Result<PsConfig, ConfigError> {
    Ok(PsConfig {
        selection: build_selection(&args)?,
        format: build_format(&args)?,
        sort: build_sort(&args)?,
        output: build_output(&args)?,
    })
}

fn build_selection(args: &ParsedArgs) -> Result<SelectionConfig, ConfigError> {
    let mode = if !args.selection.quick_pids.is_empty() {
        SelectionMode::Quick(args.selection.quick_pids.clone())
    } else if args.selection.all {
        SelectionMode::All
    } else if args.selection.all_with_tty {
        SelectionMode::AllWithTty
    } else if args.selection.all_no_leaders {
        SelectionMode::AllNoLeaders
    } else {
        SelectionMode::CurrentTty
    };

    Ok(SelectionConfig {
        mode,
        negate: args.selection.deselect,
    })
}

fn build_format(args: &ParsedArgs) -> Result<FormatConfig, ConfigError> {
    let style = if args.format.long {
        if args.format.bsd_personality {
            FormatStyle::BsdLong
        } else {
            FormatStyle::SysVLong
        }
    } else if args.format.bsd_personality {
        FormatStyle::BsdShort
    } else {
        FormatStyle::Default
    };

    Ok(FormatConfig {
        style,
        show_threads: args.format.threads != crate::cli::ThreadsFormat::None,
    })
}

fn build_sort(_args: &ParsedArgs) -> Result<SortConfig, ConfigError> {
    Ok(SortConfig {
        keys: Vec::new(),
    })
}

fn build_output(args: &ParsedArgs) -> Result<OutputConfig, ConfigError> {
    Ok(OutputConfig {
        show_header: !args.output.no_header,
        terminal_width: args.output.width,
        truncate_command: true,
    })
}