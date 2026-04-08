//! sysctl 加载配置文件兼容性测试
//!
//! 测试 sysctl 从配置文件加载参数的功能与系统 sysctl 的兼容性。
//! 所有加载测试都使用 --dry-run 选项以避免实际修改系统参数。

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

/// 测试 -p 选项加载配置文件
///
/// 验证使用 -p 选项加载配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_short() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_load_config_short", &["-p", file_path, "--dry-run"]);
}

/// 测试 --load 选项加载配置文件
///
/// 验证使用 --load 选项加载配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_long() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_load_config_long", &["--load", file_path, "--dry-run"]);
}

/// 测试 -f 选项加载配置文件
///
/// 验证使用 -f 选项加载配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_file_flag() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_file_flag",
        &["-f", file_path, "--dry-run"],
    );
}

/// 测试加载包含注释的配置文件
///
/// 验证加载包含注释行的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_with_comments() {
    let config_content =
        "# This is a comment\nkernel.hostname = testhost\n# Another comment\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_with_comments",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载包含空行的配置文件
///
/// 验证加载包含空行的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_with_empty_lines() {
    let config_content = "kernel.hostname = testhost\n\nvm.swappiness = 60\n\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_with_empty_lines",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载使用等号分隔的配置文件
///
/// 验证加载使用等号（=）分隔参数名和值的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_equals_separator() {
    let config_content = "kernel.hostname=testhost\nvm.swappiness=60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_equals_separator",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载使用空格分隔的配置文件
///
/// 验证加载使用空格分隔参数名和值的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_space_separator() {
    let config_content = "kernel.hostname testhost\nvm.swappiness 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_space_separator",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载使用斜杠分隔符的配置文件
///
/// 验证加载使用斜杠（/）作为参数名分隔符的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_slash_separator() {
    let config_content = "kernel/hostname = testhost\nvm/swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_slash_separator",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载包含多种格式的配置文件
///
/// 验证加载包含多种格式（等号、空格、斜杠）的配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_mixed_formats() {
    let config_content =
        "kernel.hostname = testhost\nvm.swappiness=60\nnet.ipv4.ip_forward 1\nkernel/ostype Linux\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_mixed_formats",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载多个配置文件
///
/// 验证一次加载多个配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_multiple_configs() {
    let config1_content = "kernel.hostname = testhost1\n";
    let config2_content = "vm.swappiness = 60\n";
    let temp_file1 = create_temp_config(config1_content);
    let temp_file2 = create_temp_config(config2_content);
    let file_path1 = temp_file1.path().to_str().unwrap();
    let file_path2 = temp_file2.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_multiple_configs",
        &["-p", file_path1, "-p", file_path2, "--dry-run"],
    );
}

/// 测试加载不存在的配置文件
///
/// 验证加载不存在的配置文件时的错误处理与系统 sysctl 一致。
#[test]
fn test_load_nonexistent_file() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_nonexistent_file",
        &["-p", "/nonexistent/config.conf", "--dry-run"],
    );
}

/// 测试加载空配置文件
///
/// 验证加载空配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_empty_config() {
    let config_content = "";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_load_empty_config", &["-p", file_path, "--dry-run"]);
}

/// 测试加载包含无效行的配置文件
///
/// 验证加载包含无效行的配置文件时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_with_invalid_lines() {
    let config_content =
        "kernel.hostname = testhost\ninvalid line without equals\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_with_invalid_lines",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载包含不存在参数的配置文件
///
/// 验证加载包含不存在参数的配置文件时的错误处理与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_with_nonexistent_params() {
    let config_content =
        "kernel.hostname = testhost\nkernel.nonexistent = value\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_with_nonexistent_params",
        &["-p", file_path, "--dry-run"],
    );
}

/// 测试加载配置文件使用 -q 选项
///
/// 验证使用 -q 选项静默加载配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_quiet() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_quiet",
        &["-p", file_path, "-q", "--dry-run"],
    );
}

/// 测试加载配置文件使用 -e 选项
///
/// 验证使用 -e 选项忽略错误加载配置文件的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_ignore_errors() {
    let config_content =
        "kernel.hostname = testhost\nkernel.nonexistent = value\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_ignore_errors",
        &["-p", file_path, "-e", "--dry-run"],
    );
}

/// 测试 --system 选项加载系统配置
///
/// 验证使用 --system 选项加载系统配置的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_system_config() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_load_system_config", &["--system", "--dry-run"]);
}

/// 测试 --system 选项与 -p 选项组合
///
/// 验证同时使用 --system 和 -p 选项的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_system_and_file() {
    let config_content = "kernel.hostname = testhost\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_system_and_file",
        &["--system", "-p", file_path, "--dry-run"],
    );
}

/// 测试加载配置文件使用 -n 选项
///
/// 验证使用 -n 选项加载配置文件时只显示值的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_values_only() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_values_only",
        &["-p", file_path, "-n", "--dry-run"],
    );
}

/// 测试加载配置文件使用 -N 选项
///
/// 验证使用 -N 选项加载配置文件时只显示名称的行为与系统 sysctl 一致。
/// 使用 --dry-run 避免实际修改系统参数。
#[test]
fn test_load_config_names_only() {
    let config_content = "kernel.hostname = testhost\nvm.swappiness = 60\n";
    let temp_file = create_temp_config(config_content);
    let file_path = temp_file.path().to_str().unwrap();

    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_load_config_names_only",
        &["-p", file_path, "-N", "--dry-run"],
    );
}
