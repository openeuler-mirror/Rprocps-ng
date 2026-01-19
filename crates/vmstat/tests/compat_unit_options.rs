//! 单位选项的兼容性测试

mod common;

use common::*;

compat_test!(test_unit_kilobytes, || {
    run_compat_test(
        "test_unit_kilobytes",
        &["-S", "k"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_megabytes, || {
    run_compat_test(
        "test_unit_megabytes",
        &["-S", "m"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_uppercase_k, || {
    run_compat_test(
        "test_unit_uppercase_k",
        &["-S", "K"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_uppercase_m, || {
    run_compat_test(
        "test_unit_uppercase_m",
        &["-S", "M"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_with_delay, || {
    run_compat_test(
        "test_unit_with_delay",
        &["-S", "m", "1", "2"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
