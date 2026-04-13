use compat_test::Comparator;

#[test]
fn test_w_default() {
    let mut comparator = Comparator::new("w");
    // w 默认输出包含实时数据（时间和动态用户信息），使用 compare_exit_code 验证基本功能
    comparator.compare_exit_code("test_w_default", &[]);
}

#[test]
fn test_w_help() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_help", &["-h"]);
}

#[test]
fn test_w_version() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_version", &["-V"]);
}

#[test]
fn test_w_no_header() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_no_header", &["-h"]);
}

#[test]
fn test_w_short_format() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_short_format", &["-s"]);
}

#[test]
fn test_w_ip_address() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_ip_address", &["-i"]);
}

#[test]
fn test_w_old_style() {
    let mut comparator = Comparator::new("w");
    comparator.compare_exit_code("test_w_old_style", &["-o"]);
}

#[test]
fn test_w_specific_user() {
    let mut comparator = Comparator::new("w");
    // 获取当前用户
    let output = std::process::Command::new("whoami")
        .output()
        .expect("Failed to execute whoami");
    let user = String::from_utf8_lossy(&output.stdout).trim().to_string();
    
    comparator.compare_exit_code("test_w_specific_user", &[&user]);
}
