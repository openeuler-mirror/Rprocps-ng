//! 配置文件集成测试
//!
//! 测试配置文件的加载和容器感知功能的启用。

use libproc::Config;
use std::env;
use std::fs;
use std::path::PathBuf;

use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// 创建临时配置文件
fn create_temp_config(content: &str) -> PathBuf {
    let temp_dir = env::temp_dir();
    let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let config_path = temp_dir.join(format!("rprocps_test_{}_{}.conf", std::process::id(), count));
    fs::write(&config_path, content).expect("Failed to write temp config");
    config_path
}

/// 清理临时配置文件
fn cleanup_temp_config(path: &PathBuf) {
    let _ = fs::remove_file(path);
}

#[test]
fn test_load_config_from_file() {
    let content = "container_aware = true\n";
    let config_path = create_temp_config(content);
    
    let config = Config::load_from_path(config_path.to_str().unwrap())
        .expect("Failed to load config");
    
    assert!(config.is_container_aware_enabled());
    
    cleanup_temp_config(&config_path);
}

#[test]
fn test_load_config_with_comments() {
    let content = r#"
# Rprocps-ng configuration file
# Enable container awareness
container_aware = true
"#;
    let config_path = create_temp_config(content);
    
    let config = Config::load_from_path(config_path.to_str().unwrap())
        .expect("Failed to load config");
    
    assert!(config.is_container_aware_enabled());
    
    cleanup_temp_config(&config_path);
}

#[test]
fn test_load_config_disabled() {
    let content = "container_aware = false\n";
    let config_path = create_temp_config(content);
    
    let config = Config::load_from_path(config_path.to_str().unwrap())
        .expect("Failed to load config");
    
    assert!(!config.is_container_aware_enabled());
    
    cleanup_temp_config(&config_path);
}

#[test]
fn test_load_config_with_multiple_options() {
    let content = r#"
# Configuration file
container_aware = true
other_option = value
another_option = 123
"#;
    let config_path = create_temp_config(content);
    
    let config = Config::load_from_path(config_path.to_str().unwrap())
        .expect("Failed to load config");
    
    assert!(config.is_container_aware_enabled());
    assert_eq!(config.get("other_option"), Some("value"));
    assert_eq!(config.get("another_option"), Some("123"));
    
    cleanup_temp_config(&config_path);
}

#[test]
fn test_load_nonexistent_config() {
    let result = Config::load_from_path("/nonexistent/path/to/config.conf");
    assert!(result.is_err());
}

#[test]
fn test_config_bool_variants() {
    let test_cases = vec![
        ("container_aware = true\n", true),
        ("container_aware = 1\n", true),
        ("container_aware = yes\n", true),
        ("container_aware = on\n", true),
        ("container_aware = false\n", false),
        ("container_aware = 0\n", false),
        ("container_aware = no\n", false),
        ("container_aware = off\n", false),
    ];
    
    for (content, expected) in test_cases {
        let config_path = create_temp_config(content);
        let config = Config::load_from_path(config_path.to_str().unwrap())
            .expect("Failed to load config");
        
        assert_eq!(
            config.is_container_aware_enabled(),
            expected,
            "Failed for content: {}",
            content
        );
        
        cleanup_temp_config(&config_path);
    }
}
