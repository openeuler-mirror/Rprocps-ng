//! pmap 组合选项兼容性测试
//!
//! 测试多个选项组合使用的情况。

use compat_test::Comparator;
use std::process;

#[test]
fn test_extended_quiet() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_extended_quiet", &["-x", "-q", &pid]);
}

#[test]
fn test_extended_show_path() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_extended_show_path", &["-x", "-p", &pid]);
}

#[test]
fn test_device_quiet() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_device_quiet", &["-d", "-q", &pid]);
}

#[test]
fn test_device_show_path() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_device_show_path", &["-d", "-p", &pid]);
}

#[test]
fn test_extended_quiet_show_path() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_extended_quiet_show_path", &["-x", "-q", "-p", &pid]);
}

#[test]
fn test_device_quiet_show_path() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_device_quiet_show_path", &["-d", "-q", "-p", &pid]);
}

#[test]
fn test_extended_with_range() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr(
        "test_extended_with_range",
        &["-x", "-A", "0x400000,0x7fffffffffff", &pid],
    );
}

#[test]
fn test_device_with_range() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr(
        "test_device_with_range",
        &["-d", "-A", "0x400000,0x7fffffffffff", &pid],
    );
}

#[test]
fn test_detailed_quiet() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_detailed_quiet", &["-X", "-q", &pid]);
}

#[test]
fn test_everything_quiet() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_everything_quiet", &["-XX", "-q", &pid]);
}

#[test]
fn test_read_rc_extended() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_read_rc_extended", &["-c", "-x", &pid]);
}

#[test]
fn test_all_display_options() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr("test_all_display_options", &["-x", "-q", "-p", &pid]);
}

#[test]
fn test_long_options_combined() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr(
        "test_long_options_combined",
        &["--extended", "--quiet", "--show-path", &pid],
    );
}

#[test]
fn test_mixed_short_long_options() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_stderr(
        "test_mixed_short_long_options",
        &["-x", "--quiet", "-p", &pid],
    );
}
