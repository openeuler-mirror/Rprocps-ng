//! 基本输出格式的兼容性测试

mod common;

use common::*;

compat_test!(test_default_output, || {
    run_compat_test(
        "test_default_output",
        &[],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_single_report, || {
    run_compat_test(
        "test_single_report",
        &["1", "1"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_multiple_reports, || {
    run_compat_test(
        "test_multiple_reports",
        &["1", "3"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_with_delay, || {
    run_compat_test(
        "test_with_delay",
        &["2", "2"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
