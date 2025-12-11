//! sysctl 属性基测试
//!
//! 本模块使用 proptest 进行属性基测试，验证 sysctl 的核心功能正确性。

use proptest::prelude::*;
use std::io::Write;
use std::path::Path;
use sysctl::collector::SysctlCollector;
use sysctl::types::SysctlParam;
use tempfile::TempDir;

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
    prop::collection::vec(valid_name_component(), 1..=5).prop_map(|components| components.join("."))
}

/// 生成有效的配置值
///
/// 配置值可以包含字母、数字、空格、下划线、连字符、点号
/// 但不能包含换行符或等号（等号会影响解析）
fn valid_config_value() -> impl Strategy<Value = String> {
    // 使用安全的字符集，避免特殊字符影响解析
    "[a-zA-Z0-9 _.-]{0,50}".prop_map(|s| s.trim().to_string())
}

/// 生成有效的注释行
///
/// 注释行以 # 或 ; 开头
fn valid_comment() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9 _.-]{0,30}".prop_map(|s| format!("# {}", s)),
        "[a-zA-Z0-9 _.-]{0,30}".prop_map(|s| format!("; {}", s)),
    ]
}

/// 将参数列表格式化为配置文件内容
fn format_config_content(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(name, value)| format!("{} = {}\n", name, value))
        .collect()
}

/// 将参数列表格式化为带注释的配置文件内容
fn format_config_with_comments(params: &[(String, String)], comments: &[String]) -> String {
    let mut lines = Vec::new();

    // 在开头添加一些注释
    for (i, comment) in comments.iter().enumerate() {
        if i < comments.len() / 2 {
            lines.push(format!("{}\n", comment));
        }
    }

    // 添加参数，中间穿插注释
    for (i, (name, value)) in params.iter().enumerate() {
        lines.push(format!("{} = {}\n", name, value));

        // 在某些参数后添加注释
        if i < comments.len() / 2 {
            if let Some(comment) = comments.get(comments.len() / 2 + i) {
                lines.push(format!("{}\n", comment));
            }
        }
    }

    lines.concat()
}

/// 将参数列表格式化为带空行的配置文件内容
fn format_config_with_empty_lines(params: &[(String, String)], empty_count: usize) -> String {
    let mut lines = Vec::new();

    // 在开头添加一些空行
    for _ in 0..empty_count / 2 {
        lines.push("\n".to_string());
    }

    // 添加参数，中间穿插空行
    for (i, (name, value)) in params.iter().enumerate() {
        lines.push(format!("{} = {}\n", name, value));

        // 在某些参数后添加空行
        if i < empty_count / 2 {
            lines.push("\n".to_string());
        }
    }

    // 在结尾添加一些空行
    for _ in 0..(empty_count - empty_count / 2) {
        lines.push("\n".to_string());
    }

    lines.concat()
}

proptest! {
    /// **Feature: sysctl, Property 1: 参数名路径转换往返一致性**
    /// **Validates: Requirements 1.2, 1.3**
    ///
    /// 对于任意有效的参数名（点号分隔格式），转换为路径后再转换回参数名，
    /// 应得到原始参数名。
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

    /// **Feature: sysctl, Property 2: 配置文件解析一致性**
    /// **Validates: Requirements 4.3, 4.4**
    ///
    /// 对于任意有效的配置文件内容（参数名=值对），解析后将结果格式化回
    /// 配置文件格式，再次解析应得到相同的参数列表。
    #[test]
    fn prop_config_file_parse_roundtrip(
        params in prop::collection::vec(
            (valid_param_name(), valid_config_value()),
            1..=10
        )
    ) {
        // 创建临时目录和配置文件
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let config_path = temp_dir.path().join("test.conf");

        // 生成配置文件内容
        let config_content = format_config_content(&params);

        // 写入配置文件
        let mut file = std::fs::File::create(&config_path).expect("Failed to create config file");
        write!(file, "{}", config_content).expect("Failed to write config");

        // 第一次解析
        let collector = SysctlCollector::new();
        let parsed1 = collector.load_file(&config_path)
            .expect("First parse should succeed");

        // 将解析结果格式化回配置文件格式
        let reformatted = format_config_content(&parsed1);

        // 写入新的配置文件
        let config_path2 = temp_dir.path().join("test2.conf");
        let mut file2 = std::fs::File::create(&config_path2).expect("Failed to create config file 2");
        write!(file2, "{}", reformatted).expect("Failed to write config 2");

        // 第二次解析
        let parsed2 = collector.load_file(&config_path2)
            .expect("Second parse should succeed");

        // 验证两次解析结果一致
        prop_assert_eq!(
            parsed1.len(), parsed2.len(),
            "Parse results have different lengths: {} vs {}",
            parsed1.len(), parsed2.len()
        );

        for (i, ((name1, value1), (name2, value2))) in parsed1.iter().zip(parsed2.iter()).enumerate() {
            prop_assert_eq!(
                name1, name2,
                "Parameter names differ at index {}: '{}' vs '{}'",
                i, name1, name2
            );
            prop_assert_eq!(
                value1, value2,
                "Parameter values differ at index {} ({}): '{}' vs '{}'",
                i, name1, value1, value2
            );
        }
    }

    /// **Feature: sysctl, Property 2 (补充): 注释行被正确忽略**
    /// **Validates: Requirements 4.3**
    ///
    /// 对于任意有效的配置文件内容，添加注释行后解析结果应与原始内容一致。
    #[test]
    fn prop_config_file_comments_ignored(
        params in prop::collection::vec(
            (valid_param_name(), valid_config_value()),
            1..=5
        ),
        comments in prop::collection::vec(valid_comment(), 0..=5)
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 创建不带注释的配置文件
        let config_path1 = temp_dir.path().join("no_comments.conf");
        let content1 = format_config_content(&params);
        std::fs::write(&config_path1, &content1).expect("Failed to write config 1");

        // 创建带注释的配置文件
        let config_path2 = temp_dir.path().join("with_comments.conf");
        let content2 = format_config_with_comments(&params, &comments);
        std::fs::write(&config_path2, &content2).expect("Failed to write config 2");

        // 解析两个文件
        let parsed1 = collector.load_file(&config_path1).expect("Parse 1 should succeed");
        let parsed2 = collector.load_file(&config_path2).expect("Parse 2 should succeed");

        // 验证解析结果一致
        prop_assert_eq!(
            parsed1.len(), parsed2.len(),
            "Adding comments changed the number of parsed parameters"
        );

        for (i, ((name1, value1), (name2, value2))) in parsed1.iter().zip(parsed2.iter()).enumerate() {
            prop_assert_eq!(
                name1, name2,
                "Parameter names differ at index {}: '{}' vs '{}'",
                i, name1, name2
            );
            prop_assert_eq!(
                value1, value2,
                "Parameter values differ at index {}: '{}' vs '{}'",
                i, value1, value2
            );
        }
    }

    /// **Feature: sysctl, Property 2 (补充): 空行被正确忽略**
    /// **Validates: Requirements 4.4**
    ///
    /// 对于任意有效的配置文件内容，添加空行后解析结果应与原始内容一致。
    #[test]
    fn prop_config_file_empty_lines_ignored(
        params in prop::collection::vec(
            (valid_param_name(), valid_config_value()),
            1..=5
        ),
        empty_line_count in 0usize..=10
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 创建不带空行的配置文件
        let config_path1 = temp_dir.path().join("no_empty.conf");
        let content1 = format_config_content(&params);
        std::fs::write(&config_path1, &content1).expect("Failed to write config 1");

        // 创建带空行的配置文件
        let config_path2 = temp_dir.path().join("with_empty.conf");
        let content2 = format_config_with_empty_lines(&params, empty_line_count);
        std::fs::write(&config_path2, &content2).expect("Failed to write config 2");

        // 解析两个文件
        let parsed1 = collector.load_file(&config_path1).expect("Parse 1 should succeed");
        let parsed2 = collector.load_file(&config_path2).expect("Parse 2 should succeed");

        // 验证解析结果一致
        prop_assert_eq!(
            parsed1.len(), parsed2.len(),
            "Adding empty lines changed the number of parsed parameters"
        );

        for (i, ((name1, value1), (name2, value2))) in parsed1.iter().zip(parsed2.iter()).enumerate() {
            prop_assert_eq!(
                name1, name2,
                "Parameter names differ at index {}: '{}' vs '{}'",
                i, name1, name2
            );
            prop_assert_eq!(
                value1, value2,
                "Parameter values differ at index {}: '{}' vs '{}'",
                i, value1, value2
            );
        }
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
