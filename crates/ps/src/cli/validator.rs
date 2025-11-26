//! 命令行参数验证器

use super::{ParsedArgs, ValidationError};

/// 验证解析后的参数
pub fn validate(args: &ParsedArgs) -> Result<(), ValidationError> {
    // 1. 验证 quick-pid 模式的约束
    validate_quick_mode(args)?;

    // 2. 验证选择器冲突
    validate_selection_conflicts(args)?;

    // 3. 验证格式选项冲突
    validate_format_conflicts(args)?;

    // 4. 验证排序选项
    validate_sort_options(args)?;

    Ok(())
}

/// 验证 quick-pid 模式
/// quick-pid 不能与其他选择选项组合使用
fn validate_quick_mode(args: &ParsedArgs) -> Result<(), ValidationError> {
    if args.selection.quick_pids.is_empty() {
        return Ok(());
    }

    // quick-pid 不能与其他选择选项组合
    let has_other_selection = args.selection.deselect
        || args.selection.all
        || args.selection.all_with_tty
        || args.selection.all_no_leaders
        || args.selection.bsd_flags.a
        || args.selection.bsd_flags.x
        || args.selection.bsd_flags.r
        || args.selection.bsd_flags.t
        || !args.selection.commands.is_empty()
        || !args.selection.real_groups.is_empty()
        || !args.selection.groups.is_empty()
        || !args.selection.pids.is_empty()
        || !args.selection.ppids.is_empty()
        || !args.selection.sids.is_empty()
        || !args.selection.ttys.is_empty()
        || !args.selection.users.is_empty()
        || !args.selection.real_users.is_empty();

    if has_other_selection {
        return Err(ValidationError::InvalidCombination(
            "quick-pid cannot be combined with other selection options".to_string(),
        ));
    }

    Ok(())
}

/// 验证选择器冲突
fn validate_selection_conflicts(args: &ParsedArgs) -> Result<(), ValidationError> {
    // -a 与 BSD x 冲突
    if args.selection.all_with_tty && args.selection.bsd_flags.x {
        return Err(ValidationError::OptionConflict(
            "option -a conflicts with BSD option x".to_string(),
        ));
    }

    // -d 与 BSD x 和 r 的组合冲突
    if args.selection.all_no_leaders && args.selection.bsd_flags.x && args.selection.bsd_flags.r {
        return Err(ValidationError::OptionConflict(
            "option -d conflicts with BSD options x and r together".to_string(),
        ));
    }

    Ok(())
}

/// 验证格式选项冲突
fn validate_format_conflicts(args: &ParsedArgs) -> Result<(), ValidationError> {
    // 检查是否有多个互斥的格式选项
    let format_count = [
        args.format.long,
        args.format.full,
        args.format.extra_full,
        args.format.user_oriented,
        args.format.jobs,
    ]
    .iter()
    .filter(|&&x| x)
    .count();

    if format_count > 1 {
        return Err(ValidationError::OptionConflict(
            "multiple format options specified".to_string(),
        ));
    }

    // 检查线程格式冲突
    if matches!(
        args.format.threads,
        super::ThreadsFormat::ShowLwp
            | super::ThreadsFormat::ShowThreads
            | super::ThreadsFormat::ShowSpid
    ) {
        // 线程格式与某些其他格式可能冲突
        // 这里可以添加更多验证逻辑
    }

    Ok(())
}

/// 验证排序选项
fn validate_sort_options(args: &ParsedArgs) -> Result<(), ValidationError> {
    // 验证排序键是否有效
    for key in &args.sort.keys {
        if key.field.is_empty() {
            return Err(ValidationError::InvalidValue("empty sort key".to_string()));
        }

        // 可以添加更多验证，比如检查排序键是否是已知的字段
        // 但为了灵活性，这里暂时允许任意字段名
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::args::*;

    #[test]
    fn test_validate_default() {
        let args = ParsedArgs::default();
        assert!(validate(&args).is_ok());
    }

    #[test]
    fn test_validate_quick_mode_conflict() {
        let mut args = ParsedArgs::default();
        args.selection.quick_pids = vec![1, 2, 3];
        args.selection.all = true;

        let result = validate(&args);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::InvalidCombination(_)
        ));
    }

    #[test]
    fn test_validate_selection_conflict() {
        let mut args = ParsedArgs::default();
        args.selection.all_with_tty = true;
        args.selection.bsd_flags.x = true;

        let result = validate(&args);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::OptionConflict(_)
        ));
    }

    #[test]
    fn test_validate_format_conflict() {
        let mut args = ParsedArgs::default();
        args.format.long = true;
        args.format.full = true;

        let result = validate(&args);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::OptionConflict(_)
        ));
    }

    #[test]
    fn test_validate_empty_sort_key() {
        let mut args = ParsedArgs::default();
        args.sort.keys.push(SortKey::new("".to_string(), false));

        let result = validate(&args);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ValidationError::InvalidValue(_)
        ));
    }
}
