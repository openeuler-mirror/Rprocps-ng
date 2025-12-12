//! -f/--forks 选项兼容性测试

mod common;

use common::*;

compat_test!(test_forks_short_option, || {
    run_compat_test(
        "test_forks_short_option",
        &["-f"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});

compat_test!(test_forks_long_option, || {
    run_compat_test(
        "test_forks_long_option",
        &["--forks"],
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
});
