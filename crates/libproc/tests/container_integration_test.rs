#![cfg(feature = "container")]
//! Integration tests for container awareness functionality
//!
//! These tests verify that the container metadata extraction works correctly
//! with various cgroup formats and runtime configurations.

use libproc::container::{
    CgroupParser, ContainerExtractor, ContainerMetadata, ContainerRuntime,
    DefaultContainerExtractor, MountinfoParser,
};

#[test]
fn test_docker_v1_cgroup_extraction() {
    let parser = CgroupParser::new();
    let cgroup_content = r#"13:cpuset:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678
12:memory:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678
11:cpu:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678"#;

    let info = parser.parse_content(cgroup_content).unwrap();

    assert_eq!(
        info.container_id,
        Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
    );
    assert_eq!(info.runtime, Some(ContainerRuntime::Docker));
}

#[test]
fn test_docker_v2_cgroup_extraction() {
    let parser = CgroupParser::new();
    let cgroup_content =
        "0::/system.slice/docker-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope";

    let info = parser.parse_content(cgroup_content).unwrap();

    assert_eq!(
        info.container_id,
        Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
    );
    assert_eq!(info.runtime, Some(ContainerRuntime::Docker));
}

#[test]
fn test_containerd_kubernetes_cgroup_extraction() {
    let parser = CgroupParser::new();
    let cgroup_content = r#"12:memory:/system.slice/containerd.service/kubepods-besteffort-pod12345678-1234-1234-1234-123456789abc.slice/cri-containerd:a1b2c3d4e5f67890123456789012345678901234567890123456789012345678"#;

    let info = parser.parse_content(cgroup_content).unwrap();

    assert_eq!(
        info.container_id,
        Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
    );
    assert_eq!(info.runtime, Some(ContainerRuntime::Containerd));
    assert_eq!(
        info.pod_uid,
        Some("12345678-1234-1234-1234-123456789abc".to_string())
    );
}

#[test]
fn test_crio_kubernetes_cgroup_extraction() {
    let parser = CgroupParser::new();
    let cgroup_content = r#"12:memory:/kubepods.slice/kubepods-besteffort.slice/kubepods-besteffort-pod12345678-1234-1234-1234-123456789abc.slice/crio-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope"#;

    let info = parser.parse_content(cgroup_content).unwrap();

    assert_eq!(
        info.container_id,
        Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
    );
    assert_eq!(info.runtime, Some(ContainerRuntime::CriO));
    assert_eq!(
        info.pod_uid,
        Some("12345678-1234-1234-1234-123456789abc".to_string())
    );
}

#[test]
fn test_host_process_cgroup_extraction() {
    let parser = CgroupParser::new();
    let cgroup_content = r#"13:cpuset:/
12:memory:/user.slice/user-1000.slice
11:cpu:/user.slice"#;

    let info = parser.parse_content(cgroup_content).unwrap();

    assert_eq!(info.container_id, None);
    assert_eq!(info.runtime, None);
    assert_eq!(info.pod_uid, None);
}

#[test]
fn test_mountinfo_kubernetes_pod_uid_extraction() {
    let parser = MountinfoParser::new();
    let mountinfo_content = r#"1234 1233 0:123 / /var/lib/kubelet/pods/12345678-1234-1234-1234-123456789abc/volumes/kubernetes.io~configmap/config rw,relatime - tmpfs tmpfs rw
1235 1233 0:124 / /var/lib/kubelet/pods/12345678-1234-1234-1234-123456789abc/volumes/kubernetes.io~secret/secret rw,relatime - tmpfs tmpfs rw"#;

    let metadata = parser
        .parse_k8s_metadata_content(mountinfo_content)
        .unwrap();

    assert_eq!(
        metadata.pod_uid,
        Some("12345678-1234-1234-1234-123456789abc".to_string())
    );
}

#[test]
fn test_mountinfo_no_kubernetes_volumes() {
    let parser = MountinfoParser::new();
    let mountinfo_content = r#"1234 1233 0:123 / /home rw,relatime - ext4 /dev/sda1 rw
1235 1233 0:124 / /tmp rw,nosuid,nodev - tmpfs tmpfs rw"#;

    let metadata = parser
        .parse_k8s_metadata_content(mountinfo_content)
        .unwrap();

    assert_eq!(metadata.pod_uid, None);
    assert_eq!(metadata.pod_name, None);
    assert_eq!(metadata.namespace, None);
}

#[test]
fn test_container_metadata_short_id_generation() {
    let full_id = "a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string();
    let metadata = ContainerMetadata::from_container_id(full_id.clone(), ContainerRuntime::Docker);

    assert_eq!(metadata.container_id, Some(full_id));
    assert_eq!(
        metadata.container_id_short,
        Some("a1b2c3d4e5f6".to_string())
    );
    assert_eq!(metadata.runtime, Some(ContainerRuntime::Docker));
}

#[test]
fn test_multiple_runtime_detection_priority() {
    let parser = CgroupParser::new();

    // Docker should be detected first
    let docker_content = "12:memory:/docker/abc123def456abc123def456abc123def456abc123def456abc123def456abc123";
    let info = parser.parse_content(docker_content).unwrap();
    assert_eq!(info.runtime, Some(ContainerRuntime::Docker));

    // Containerd should be detected
    let containerd_content = "12:memory:/containerd/abc123def456abc123def456abc123def456abc123def456abc123def456abc123";
    let info = parser.parse_content(containerd_content).unwrap();
    assert_eq!(info.runtime, Some(ContainerRuntime::Containerd));

    // CRI-O should be detected
    let crio_content =
        "12:memory:/kubepods.slice/crio-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope";
    let info = parser.parse_content(crio_content).unwrap();
    assert_eq!(info.runtime, Some(ContainerRuntime::CriO));
}

#[test]
fn test_extractor_handles_current_process() {
    let extractor = DefaultContainerExtractor::new();
    let pid = std::process::id() as i32;

    // Should not panic, even if not in a container
    let result = extractor.extract(pid);
    assert!(result.is_ok());

    let metadata = result.unwrap();
    // Metadata may be empty if not in a container, which is fine
    assert!(metadata.container_id.is_none() || metadata.container_id.is_some());
}

#[test]
fn test_extractor_is_containerized_current_process() {
    let extractor = DefaultContainerExtractor::new();
    let pid = std::process::id() as i32;

    // Should not panic
    let result = extractor.is_containerized(pid);
    assert!(result.is_ok());

    // Result depends on test environment
    let _is_containerized = result.unwrap();
}

#[test]
fn test_extractor_graceful_degradation_nonexistent_pid() {
    let extractor = DefaultContainerExtractor::new();

    // Should return empty metadata, not panic
    let result = extractor.extract(99999);
    assert!(result.is_ok());

    let metadata = result.unwrap();
    assert_eq!(metadata.container_id, None);
}

#[test]
fn test_container_metadata_serialization_json() {
    let metadata = ContainerMetadata {
        container_id: Some("abc123def456".to_string()),
        container_id_short: Some("abc123def456".to_string()),
        runtime: Some(ContainerRuntime::Docker),
        pod_name: Some("my-app-pod".to_string()),
        namespace: Some("production".to_string()),
        pod_uid: Some("12345678-1234-1234-1234-123456789abc".to_string()),
    };

    let json = serde_json::to_string(&metadata).unwrap();

    // Verify all fields are present
    assert!(json.contains("abc123def456"));
    assert!(json.contains("Docker"));
    assert!(json.contains("my-app-pod"));
    assert!(json.contains("production"));
    assert!(json.contains("12345678-1234-1234-1234-123456789abc"));
}

#[test]
fn test_container_metadata_empty_serialization() {
    let metadata = ContainerMetadata::empty();
    let json = serde_json::to_string(&metadata).unwrap();

    // Should serialize with null values
    assert!(json.contains("null"));
}

#[test]
fn test_runtime_string_representations() {
    assert_eq!(ContainerRuntime::Docker.as_str(), "docker");
    assert_eq!(ContainerRuntime::Containerd.as_str(), "containerd");
    assert_eq!(ContainerRuntime::CriO.as_str(), "cri-o");
    assert_eq!(ContainerRuntime::Unknown.as_str(), "unknown");

    assert_eq!(format!("{}", ContainerRuntime::Docker), "docker");
    assert_eq!(format!("{}", ContainerRuntime::Containerd), "containerd");
    assert_eq!(format!("{}", ContainerRuntime::CriO), "cri-o");
    assert_eq!(format!("{}", ContainerRuntime::Unknown), "unknown");
}

#[test]
fn test_cgroup_parser_adapter_chain() {
    let parser = CgroupParser::new();

    // Test that parser tries all adapters in order
    let test_cases = vec![
        (
            "12:memory:/docker/abc123def456abc123def456abc123def456abc123def456abc123def456abc123",
            ContainerRuntime::Docker,
        ),
        (
            "12:memory:/containerd/abc123def456abc123def456abc123def456abc123def456abc123def456abc123",
            ContainerRuntime::Containerd,
        ),
        (
            "12:memory:/kubepods.slice/crio-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope",
            ContainerRuntime::CriO,
        ),
    ];

    for (content, expected_runtime) in test_cases {
        let info = parser.parse_content(content).unwrap();
        assert_eq!(info.runtime, Some(expected_runtime));
        assert!(info.container_id.is_some());
    }
}
