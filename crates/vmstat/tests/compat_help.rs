//! 帮助和版本选项的兼容性测试

mod common;

use common::*;

compat_test!(test_help_short, || {
    run_compat_test(
        "test_help_short",
        &["-h"],
        &[CompareMode::ExitCode],
    );
});

compat_test!(test_help_long, || {
    run_compat_test(
        "test_help_long",
        &["--help"],
        &[CompareMode::ExitCode],
    );
});

// 注意：--version 不进行兼容性测试，因为版本信息会有差异