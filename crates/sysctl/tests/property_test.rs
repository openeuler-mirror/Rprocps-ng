//! sysctl 属性基测试
//!
//! 本模块使用 proptest 进行属性基测试，验证 sysctl 的核心功能正确性。

use proptest::prelude::*;
use sysctl::types::SysctlParam;
use std::path::Path;

/// 生成有效的参数名组件
///
/// 参数名组件必须：
/// - 非空
/// - 不包含点号（.）或斜杠（/）
/// - 只包含有效字符（字母、数字、下划线、连字符）
fn valid_name_component() -> impl Strategy<Value = String> {
    // 使用字母、数字、下划线、连字符组成的字符串
    // 长度限制在 1-32 之间，避免生成过长的名称
    "[a-zA-Z][a-zA-Z0-9_-]{0,31}".prop_filter("component must not be empty", |s| !s.is_empty())
}

/// 生成有效的参数名（点号分隔格式）
///
/// 参数名由 1-5 个组件组成，用点号分隔
fn valid_param_name() -> impl Strategy<Value = String> {
    prop::collection::vec(valid_name_component(), 1..=5)
        .prop_map(|components| components.join("."))
}

proptest! {
    /// **Feature: sysctl, Property 1: 参数名路径转换往返一致性**
    /// **Validates: Requirements 1.2, 1.3**
    ///
    /// 对于任意有效的参数名（点号分隔格式），转换为路径后再转换回参数名，
    /// 应得到原始参数名。
    ///
    /// 这验证了：
    /// - 需求 1.2: 点号分隔的参数名正确解析
    /// - 需求 1.3: 斜杠分隔的参数名正确解析
    #[test]
    fn prop_name_to_path_roundtrip(name in valid_param_name()) {
        // 将参数名转换为路径
        let path = SysctlParam::name_to_path(&name);
        
        // 从路径创建 SysctlParam
        let param = SysctlParam::from_path(&path)
            .expect("from_path should succeed for valid path");
        
        // 验证往返一致性
        prop_assert_eq!(
            &param.name, &name,
            "Round-trip failed: '{}' -> '{}' -> '{}'",
            name, path.display(), param.name
        );
    }

    /// **Feature: sysctl, Property 1 (补充): 斜杠分隔参数名规范化**
    /// **Validates: Requirements 1.2, 1.3**
    ///
    /// 对于任意有效的参数名，使用斜杠分隔格式创建后，
    /// 应该被规范化为点号分隔格式。
    #[test]
    fn prop_slash_name_normalized_to_dot(name in valid_param_name()) {
        // 将点号分隔的名称转换为斜杠分隔
        let slash_name = name.replace('.', "/");
        
        // 使用斜杠分隔的名称创建 SysctlParam
        let param = SysctlParam::from_name(&slash_name);
        
        // 验证名称被规范化为点号分隔
        prop_assert_eq!(
            &param.name, &name,
            "Normalization failed: '{}' should normalize to '{}'",
            slash_name, name
        );
    }

    /// **Feature: sysctl, Property 1 (补充): 自定义根路径往返一致性**
    /// **Validates: Requirements 1.2, 1.3**
    ///
    /// 对于任意有效的参数名和自定义根路径，转换为路径后再转换回参数名，
    /// 应得到原始参数名。
    #[test]
    fn prop_name_to_path_roundtrip_with_custom_root(name in valid_param_name()) {
        let custom_root = Path::new("/tmp/test_proc_sys");
        
        // 将参数名转换为路径（使用自定义根路径）
        let path = SysctlParam::name_to_path_with_root(&name, custom_root);
        
        // 从路径创建 SysctlParam（使用相同的自定义根路径）
        let param = SysctlParam::from_path_with_root(&path, custom_root)
            .expect("from_path_with_root should succeed for valid path");
        
        // 验证往返一致性
        prop_assert_eq!(
            &param.name, &name,
            "Round-trip with custom root failed: '{}' -> '{}' -> '{}'",
            name, path.display(), param.name
        );
    }

    /// **Feature: sysctl, Property 1 (补充): normalize_name 幂等性**
    /// **Validates: Requirements 1.2, 1.3**
    ///
    /// 对于任意有效的参数名，规范化操作应该是幂等的：
    /// normalize(normalize(name)) == normalize(name)
    #[test]
    fn prop_normalize_name_idempotent(name in valid_param_name()) {
        let normalized_once = SysctlParam::normalize_name(&name);
        let normalized_twice = SysctlParam::normalize_name(&normalized_once);
        
        prop_assert_eq!(
            &normalized_once, &normalized_twice,
            "normalize_name is not idempotent: '{}' -> '{}' -> '{}'",
            name, normalized_once, normalized_twice
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 边界情况：单组件参数名
    #[test]
    fn test_single_component_roundtrip() {
        let name = "kernel";
        let path = SysctlParam::name_to_path(name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, name);
    }

    /// 边界情况：深层嵌套参数名
    #[test]
    fn test_deeply_nested_roundtrip() {
        let name = "net.ipv4.conf.all.forwarding";
        let path = SysctlParam::name_to_path(name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, name);
    }

    /// 边界情况：包含下划线的参数名
    #[test]
    fn test_underscore_name_roundtrip() {
        let name = "net.ipv4.ip_forward";
        let path = SysctlParam::name_to_path(name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, name);
    }

    /// 边界情况：包含连字符的参数名
    #[test]
    fn test_hyphen_name_roundtrip() {
        let name = "kernel.core-pattern";
        let path = SysctlParam::name_to_path(name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, name);
    }

    /// 边界情况：包含数字的参数名
    #[test]
    fn test_numeric_name_roundtrip() {
        let name = "net.ipv6.conf.eth0.accept_ra";
        let path = SysctlParam::name_to_path(name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, name);
    }
}
