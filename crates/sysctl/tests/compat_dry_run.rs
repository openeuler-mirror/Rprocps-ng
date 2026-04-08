//! sysctl --dry-run 选项兼容性测试
//!
//! 测试 sysctl --dry-run 选项的功能与系统 sysctl 的兼容性。
//! --dry-run 选项应该模拟操作但不实际修改系统参数。

use compat_test::Comparator;
use std::io::Write;
use tempfile::NamedTempFile;

/// 创建临时配置文件
///
/// 创建一个包含指定内容的临时配置文件，用于测试。
fn create_temp_config(content: &str) -> NamedTempFile {
    let mut file = NamedTempFile::new().expect("Failed to create temp file");
    file.write_all(content.as_bytes())
        .expect("Failed to write to temp file");
    file.flush().expect("Failed to flush temp file");
    file
}

/// 测试写入操作使用 --dry-run
///
/// 验证使用 --dry-run 选项进行写入操作时，不实际修改系统参数。
#[test]
fn test_write_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_with_dry_run",
        &["-w", "kernel.hostname=testhost", "--dry-run"],
    );
}

/// 测试多个写入操作使用 --dry-run
///
/// 验证使用 --dry-run 选项进行多个写入操作时的行为与系统 sysctl 一致。
#[test]
fn test_multiple_writes_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_multiple_writes_with_dry_run",
        &[
            "-w",
            "kernel.hostname=testhost",
            "vm.swappiness=60",
            "net.ipv4.ip_forward=1",
            "--dry-run",
        ],
    );
}

/// 测试加载配置文件使用 --dry-run
///
/// 验证使用 --dry-run 选项加载配置文件时，不实际修改系统参数。
#[test]
fn test_load_config_with_dry_run() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_with_dry_run",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载多个配置文件使用 --dry-run
///
/// 验证使用 --dry-run 选项加载多个配置文件时的行为与系统 sysctl 一致。
#[test]
fn test_load_multiple_configs_with_dry_run() {
    let config1_content = "kernel.hostname = testhost1\n";
    let config2_content = "vm.swappiness = 60\n";
    let temp_file1 = create_temp_config(config1_content);
    let temp_file2 = create_temp_config(config2_content);
    let file_path1 = temp_file1.path().to_str().unwrap();
    let file_path2 = temp_file2.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_multiple_configs_with_dry_run",
        &["-p", file_path1, "-p", file_path2, "--dry-run"],
    );
}

/// 测试读取操作使用 --dry-run
///
/// 验证使用 --dry-run 选项进行读取操作时，应该正常执行（读取不修改系统）。
#[test]
fn test_read_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_read_with_dry_run", &["kernel.ostype", "--dry-run"]);
}

/// 测试读取多个参数使用 --dry-run
///
/// 验证使用 --dry-run 选项读取多个参数时的行为与系统 sysctl 一致。
#[test]
fn test_read_multiple_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_read_multiple_with_dry_run",
        &["kernel.ostype", "kernel.osrelease", "--dry-run"],
    );
}

/// 测试显示所有参数使用 --dry-run
///
/// 验证使用 --dry-run 选项显示所有参数时的行为与系统 sysctl 一致。
#[test]
fn test_display_all_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_display_all_with_dry_run", &["-a", "--dry-run"]);
}

/// 测试写入操作使用 --dry-run 和 -q 选项
///
/// 验证同时使用 --dry-run 和 -q 选项进行写入操作时的行为与系统 sysctl 一致。
#[test]
fn test_write_dry_run_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_dry_run_quiet",
        &["-w", "kernel.hostname=testhost", "--dry-run", "-q"],
    );
}

/// 测试写入操作使用 --dry-run 和 -e 选项
///
/// 验证同时使用 --dry-run 和 -e 选项进行写入操作时的行为与系统 sysctl 一致。
#[test]
fn test_write_dry_run_ignore_errors() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_dry_run_ignore_errors",
        &[
            "-w",
            "kernel.hostname=testhost",
            "kernel.nonexistent=value",
            "--dry-run",
            "-e",
        ],
    );
}

/// 测试加载配置使用 --dry-run 和 -q 选项
///
/// 验证同时使用 --dry-run 和 -q 选项加载配置时的行为与系统 sysctl 一致。
#[test]
fn test_load_dry_run_quiet() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_dry_run_quiet",
        &["-p", file_path, "--dry-run", "-q"],
    );
}

/// 测试加载配置使用 --dry-run 和 -e 选项
///
/// 验证同时使用 --dry-run 和 -e 选项加载配置时的行为与系统 sysctl 一致。
#[test]
fn test_load_dry_run_ignore_errors() {
    let config_content =
        "kernel.hostname = testhost\nkernel.nonexistent = value\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_dry_run_ignore_errors",
        &["-p", file_path, "--dry-run", "-e"],
    );
}

/// 测试写入不存在的参数使用 --dry-run
///
/// 验证使用 --dry-run 选项写入不存在的参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_nonexistent_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_nonexistent_with_dry_run",
        &["-w", "kernel.nonexistent=value", "--dry-run"],
    );
}

/// 测试写入只读参数使用 --dry-run
///
/// 验证使用 --dry-run 选项写入只读参数时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_readonly_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_readonly_with_dry_run",
        &["-w", "kernel.ostype=Linux", "--dry-run"],
    );
}

/// 测试写入无效值使用 --dry-run
///
/// 验证使用 --dry-run 选项写入无效值时的错误处理与系统 sysctl 一致。
#[test]
fn test_write_invalid_value_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_invalid_value_with_dry_run",
        &["-w", "vm.swappiness=invalid", "--dry-run"],
    );
}

/// 测试加载不存在的配置文件使用 --dry-run
///
/// 验证使用 --dry-run 选项加载不存在的配置文件时的错误处理与系统 sysctl 一致。
#[test]
fn test_load_nonexistent_file_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_nonexistent_file_with_dry_run",
        &["-p", "/nonexistent/config.conf", "--dry-run"],
    );
}

/// 测试 --system 选项使用 --dry-run
///
/// 验证使用 --dry-run 选项加载系统配置时的行为与系统 sysctl 一致。
#[test]
fn test_system_with_dry_run() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_system_with_dry_run", &["--system", "--dry-run"]);
}

/// 测试写入操作使用 --dry-run 和 -n 选项
///
/// 验证同时使用 --dry-run 和 -n 选项进行写入操作时的行为与系统 sysctl 一致。
#[test]
fn test_write_dry_run_values_only() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_write_dry_run_values_only",
        &["-w", "kernel.hostname=testhost", "--dry-run", "-n"],
    );
}

/// 测试加载配置使用 --dry-run 和 -n 选项
///
/// 验证同时使用 --dry-run 和 -n 选项加载配置时的行为与系统 sysctl 一致。
#[test]
fn test_load_dry_run_values_only() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_dry_run_values_only",
        &["-p", file_path, "--dry-run", "-n"],
    );
}
