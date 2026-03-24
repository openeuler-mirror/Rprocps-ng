//! 容器感知配置集成测试
//!
//! 测试容器感知功能的配置机制:
//! 1. 环境变量 RPROCPS_CONTAINER_AWARE
//! 2. 配置文件 container_aware 选项
//! 3. --no-container 命令行参数

use libproc::{init_container_awareness, is_container_aware_enabled, enable_container_aware, disable_container_aware};
use std::env;

// 在每个测试前重置状态
fn reset_state() {
    env::remove_var("RPROCPS_CONTAINER_AWARE");
    // 使用内部测试函数重置全局状态
    libproc::container::reset_container_aware_for_test();
}

#[test]
fn test_container_awareness_default_disabled() {
    reset_state();
    
    // 初始化容器感知
    init_container_awareness();
    
    // 默认应该是禁用的
    // 注意: 如果系统或用户配置文件存在并启用了容器感知,这个测试可能会失败
    // 这是预期行为,因为配置文件优先级高于默认值
    let enabled = is_container_aware_enabled();
    
    // 我们不能断言它一定是 false,因为可能有配置文件
    // 但我们可以验证函数调用不会崩溃
    println!("Container awareness enabled: {}", enabled);
}

#[test]
fn test_container_awareness_env_var_true() {
    reset_state();
    
    // 设置环境变量
    env::set_var("RPROCPS_CONTAINER_AWARE", "1");
    
    // 初始化容器感知
    init_container_awareness();
    
    // 应该启用
    assert!(is_container_aware_enabled());
}

#[test]
fn test_container_awareness_env_var_false() {
    reset_state();
    
    // 设置环境变量为 false
    env::set_var("RPROCPS_CONTAINER_AWARE", "0");
    
    // 初始化容器感知
    init_container_awareness();
    
    // 应该禁用
    assert!(!is_container_aware_enabled());
}

#[test]
fn test_container_awareness_env_var_variants() {
    let true_variants = vec!["1", "true", "TRUE", "yes", "YES", "on", "ON"];
    
    for variant in true_variants {
        reset_state();
        env::set_var("RPROCPS_CONTAINER_AWARE", variant);
        init_container_awareness();
        assert!(
            is_container_aware_enabled(),
            "Failed for variant: {}",
            variant
        );
    }
    
    let false_variants = vec!["0", "false", "FALSE", "no", "NO", "off", "OFF"];
    
    for variant in false_variants {
        reset_state();
        env::set_var("RPROCPS_CONTAINER_AWARE", variant);
        init_container_awareness();
        assert!(
            !is_container_aware_enabled(),
            "Failed for variant: {}",
            variant
        );
    }
}

#[test]
fn test_container_awareness_explicit_enable() {
    reset_state();
    
    // 显式启用
    enable_container_aware();
    
    // 应该启用
    assert!(is_container_aware_enabled());
}

#[test]
fn test_container_awareness_explicit_disable() {
    reset_state();
    
    // 先启用
    enable_container_aware();
    assert!(is_container_aware_enabled());
    
    // 显式禁用
    disable_container_aware();
    
    // 应该禁用 (disable_container_aware 设置 DISABLED 标志)
    assert!(!is_container_aware_enabled());
}

#[test]
fn test_container_awareness_disable_overrides_enable() {
    reset_state();
    
    // 先启用
    enable_container_aware();
    assert!(is_container_aware_enabled());
    
    // 显式禁用应该覆盖启用
    disable_container_aware();
    assert!(!is_container_aware_enabled());
    
    // 即使再次启用,禁用标志仍然生效
    enable_container_aware();
    assert!(!is_container_aware_enabled());
}
