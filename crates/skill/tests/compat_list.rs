//! 信号列表兼容性测试
//!
//! 本测试模块验证 skill 工具的信号列表显示功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-l`, `--list`, `-L`, `--table` 选项。

use compat_test::Comparator;

/// 测试 `-l` 短选项显示信号列表
#[test]
fn test_list_short() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_list_short", &["-l"]);
}

/// 测试 `--list` 长选项显示信号列表
#[test]
fn test_list_long() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_list_long", &["--list"]);
}

/// 测试 `-L` 短选项显示信号表格
#[test]
fn test_table_short() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_table_short", &["-L"]);
}

/// 测试 `--table` 长选项显示信号表格
#[test]
fn test_table_long() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_table_long", &["--table"]);
}
