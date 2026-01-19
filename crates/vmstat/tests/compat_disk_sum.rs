//! 兼容性测试：-D/--disk-sum 选项
//!
//! 测试磁盘统计摘要功能与原生 vmstat 的兼容性

mod common;

use common::*;

compat_test!(test_disk_summary_basic, || {
    run_compat_test(
        "test_disk_summary_basic",
        &["-D"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_disk_summary_long_option, || {
    run_compat_test(
        "test_disk_summary_long_option",
        &["--disk-sum"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
