//! 组合选项的兼容性测试

mod common;

use common::*;

compat_test!(test_active_with_timestamp, || {
    run_compat_test(
        "test_active_with_timestamp",
        &["-a", "-t"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_wide_with_timestamp, || {
    run_compat_test(
        "test_wide_with_timestamp",
        &["-w", "-t"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_active_wide, || {
    run_compat_test(
        "test_active_wide",
        &["-a", "-w"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_with_active, || {
    run_compat_test(
        "test_unit_with_active",
        &["-S", "m", "-a"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_with_wide, || {
    run_compat_test(
        "test_unit_with_wide",
        &["-S", "m", "-w"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_all_format_options, || {
    run_compat_test(
        "test_all_format_options",
        &["-a", "-w", "-t"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_unit_with_all_formats, || {
    run_compat_test(
        "test_unit_with_all_formats",
        &["-S", "m", "-a", "-w", "-t"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_disk_with_unit, || {
    run_compat_test(
        "test_disk_with_unit",
        &["-d", "-S", "m"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_slab_with_unit, || {
    run_compat_test(
        "test_slab_with_unit",
        &["-m", "-S", "m"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
