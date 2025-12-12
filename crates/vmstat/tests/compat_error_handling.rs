//! 错误处理的兼容性测试

mod common;

use common::*;

compat_test!(test_invalid_unit, || {
    run_compat_test(
        "test_invalid_unit",
        &["-S", "x"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_invalid_delay, || {
    run_compat_test(
        "test_invalid_delay",
        &["abc"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_invalid_count, || {
    run_compat_test(
        "test_invalid_count",
        &["1", "abc"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_negative_delay, || {
    run_compat_test(
        "test_negative_delay",
        &["-1"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_zero_delay, || {
    run_compat_test(
        "test_zero_delay",
        &["0"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_invalid_partition, || {
    run_compat_test(
        "test_invalid_partition",
        &["-p", "nonexistent"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_conflicting_options_disk, || {
    run_compat_test(
        "test_conflicting_options_disk",
        &["-d", "-D"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_partition_without_name, || {
    run_compat_test(
        "test_partition_without_name",
        &["-p"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_unit_without_value, || {
    run_compat_test(
        "test_unit_without_value",
        &["-S"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_too_many_arguments, || {
    run_compat_test(
        "test_too_many_arguments",
        &["1", "2", "3"],
        &[CompareMode::ExitCode],
    );
});