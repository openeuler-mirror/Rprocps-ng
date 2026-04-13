use compat_test::Comparator;

#[test]
fn test_watch_help() {
    let mut comparator = Comparator::new("watch");
    comparator.compare_exit_code("test_watch_help", &["-h"]);
}

#[test]
fn test_watch_version() {
    let mut comparator = Comparator::new("watch");
    comparator.compare_exit_code("test_watch_version", &["-v"]);
}

#[test]
fn test_watch_equexit() {
    let mut comparator = Comparator::new("watch");
    // -q 1: exit when output does not change for 1 cycle
    comparator.compare_exit_code("test_watch_equexit", &["-n", "0.1", "-q", "1", "echo", "a"]);
}

#[test]
fn test_watch_errexit() {
    let mut comparator = Comparator::new("watch");
    // -e: exit if command has a non-zero exit
    comparator.compare_exit_code("test_watch_errexit", &["-n", "0.1", "-e", "false"]);
}

#[test]
fn test_watch_chgexit() {
    let mut comparator = Comparator::new("watch");
    // -g: exit when output changes
    // date command output changes every second
    comparator.compare_exit_code("test_watch_chgexit", &["-n", "1", "-g", "date"]);
}
