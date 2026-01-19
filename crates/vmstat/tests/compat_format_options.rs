//! 格式选项的兼容性测试

mod common;

use common::*;

compat_test!(test_active_inactive, || {
    run_compat_test(
        "test_active_inactive",
        &["-a"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_forks, || {
    run_compat_test(
        "test_forks",
        &["-f"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_slab, || {
    run_compat_test(
        "test_slab",
        &["-m"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_stats, || {
    run_compat_test(
        "test_stats",
        &["-s"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_disk_stats, || {
    run_compat_test(
        "test_disk_stats",
        &["-d"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_disk_summary, || {
    run_compat_test(
        "test_disk_summary",
        &["-D"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_partition_stats, || {
    run_compat_test(
        "test_partition_stats",
        &["-p", "sda1"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_wide_output, || {
    run_compat_test(
        "test_wide_output",
        &["-w"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_timestamp, || {
    run_compat_test(
        "test_timestamp",
        &["-t"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
