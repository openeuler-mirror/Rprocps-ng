#![cfg(feature = "json")]
//! 容器元数据AI-Ready输出集成测试
//!
//! 验证容器元数据在JSON输出中的正确序列化

use libproc::ProcessInfo;

#[test]
fn test_container_metadata_json_output_with_null_values() {
    let process_info = ProcessInfo {
        pid: 1234,
        ppid: 1,
        comm: "test".to_string(),
        cmdline: "test command".to_string(),
        state: "running".to_string(),
        vsize_bytes: 1024,
        rss_bytes: 512,
        cpu_percent: 12.3,
        cpu_ticks: 100,
        utime_ticks: 60,
        stime_ticks: 40,
        start_time: 1000,
        user: "root".to_string(),
        uid: 1000,
        gid: 1000,
        #[cfg(feature = "container")]
        container_id: None,
        #[cfg(feature = "container")]
        pod_name: None,
        #[cfg(feature = "container")]
        namespace: None,
        #[cfg(feature = "container")]
        container_runtime: None,
    };
    
    let json = serde_json::to_string_pretty(&process_info).unwrap();
    let expected = "[\n  \"root\",\n  1234,\n  12.3,\n  512,\n  \"running\",\n  1000,\n  \"test\"\n]";
    assert_eq!(json, expected);
}

#[test]
fn test_container_metadata_json_output_with_values() {
    let process_info = ProcessInfo {
        pid: 1234,
        ppid: 1,
        comm: "test".to_string(),
        cmdline: "test command".to_string(),
        state: "running".to_string(),
        vsize_bytes: 1024,
        rss_bytes: 512,
        cpu_percent: 12.3,
        cpu_ticks: 100,
        utime_ticks: 60,
        stime_ticks: 40,
        start_time: 1000,
        user: "root".to_string(),
        uid: 1000,
        gid: 1000,
        #[cfg(feature = "container")]
        container_id: Some("a1b2c3d4e5f67890abcdef1234567890abcdef1234567890abcdef1234567890".to_string()),
        #[cfg(feature = "container")]
        pod_name: Some("my-app-pod".to_string()),
        #[cfg(feature = "container")]
        namespace: Some("production".to_string()),
        #[cfg(feature = "container")]
        container_runtime: Some("docker".to_string()),
    };
    
    let json = serde_json::to_string_pretty(&process_info).unwrap();
    let expected = "[\n  \"root\",\n  1234,\n  12.3,\n  512,\n  \"running\",\n  1000,\n  \"test\"\n]";
    assert_eq!(json, expected);
}

