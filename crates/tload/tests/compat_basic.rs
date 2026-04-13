use compat_test::Comparator;

#[test]
fn test_tload_help() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_exit_code("test_tload_help", &["-h"]);
}

#[test]
fn test_tload_version() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_exit_code("test_tload_version", &["-V"]);
}

#[test]
fn test_tload_invalid_option() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_exit_code("test_tload_invalid_option", &["--invalid-option"]);
}

#[test]
fn test_tload_missing_delay() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_exit_code("test_tload_missing_delay", &["-d"]);
}

#[test]
fn test_tload_missing_scale() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_exit_code("test_tload_missing_scale", &["-s"]);
}
