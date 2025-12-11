//! w 属性基测试
//!
//! 本模块使用 proptest 进行属性基测试，验证 w 命令的核心功能正确性。

use proptest::prelude::*;
use std::time::{Duration, SystemTime};
use w::formatter::WFormatter;
use w::types::{OutputFormat, SystemInfo, UserSession};

/// 生成有效的用户名
///
/// 用户名必须：
/// - 非空
/// - 只包含有效字符（字母、数字、下划线）
/// - 长度限制在 1-32 之间
fn valid_username() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,7}".prop_filter("username must not be empty", |s| !s.is_empty())
}

/// 生成有效的终端名
///
/// 终端名格式：pts/N 或 ttyN
fn valid_tty() -> impl Strategy<Value = String> {
    prop_oneof![
        (0u32..256).prop_map(|n| format!("pts/{}", n)),
        (1u32..64).prop_map(|n| format!("tty{}", n)),
    ]
}

/// 生成有效的远程主机名（可选）
fn valid_from() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        Just(None),
        "[a-z][a-z0-9.-]{0,15}".prop_map(Some),
        "192\\.168\\.[0-9]{1,3}\\.[0-9]{1,3}".prop_map(Some),
    ]
}

/// 生成有效的命令名
fn valid_what() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("-".to_string()),
        "[a-z][a-z0-9_-]{0,15}".prop_filter("what must not be empty", |s| !s.is_empty()),
        "[a-z][a-z0-9_-]{0,7} [a-z0-9_.-]{0,15}"
            .prop_filter("what must not be empty", |s| !s.is_empty()),
    ]
}

/// 生成有效的 Duration（空闲时间、CPU 时间等）
fn valid_duration() -> impl Strategy<Value = Duration> {
    (0u64..86400 * 7, 0u32..1_000_000_000).prop_map(|(secs, nanos)| Duration::new(secs, nanos))
}

/// 生成有效的登录时间
///
/// 登录时间应该在过去 7 天内
fn valid_login_time() -> impl Strategy<Value = SystemTime> {
    (0u64..86400 * 7).prop_map(|secs_ago| {
        SystemTime::now()
            .checked_sub(Duration::from_secs(secs_ago))
            .unwrap_or(SystemTime::now())
    })
}

/// 生成有效的用户会话
fn valid_user_session() -> impl Strategy<Value = UserSession> {
    (
        valid_username(),
        valid_tty(),
        valid_from(),
        valid_login_time(),
        valid_duration(),
        valid_duration(),
        valid_duration(),
        valid_what(),
    )
        .prop_map(
            |(user, tty, from, login_time, idle, jcpu, pcpu, what)| UserSession {
                user,
                tty,
                from,
                login_time,
                idle,
                jcpu,
                pcpu,
                what,
            },
        )
}

/// 生成有效的负载平均值
fn valid_load_average() -> impl Strategy<Value = (f64, f64, f64)> {
    (0.0f64..100.0, 0.0f64..100.0, 0.0f64..100.0)
}

/// 生成有效的系统运行时间
fn valid_uptime() -> impl Strategy<Value = Duration> {
    (60u64..86400 * 365).prop_map(Duration::from_secs)
}

/// 生成有效的系统信息（用户数将根据会话列表计算）
fn valid_system_info(user_count: u32) -> impl Strategy<Value = SystemInfo> {
    (valid_uptime(), valid_load_average()).prop_map(move |(uptime, load_average)| SystemInfo {
        current_time: SystemTime::now(),
        uptime,
        users: user_count,
        load_average,
    })
}

/// 从格式化输出中提取标题行中的用户数
///
/// 标题行格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
/// 或: " HH:MM:SS up X days, HH:MM, 1 user, load average: X.XX, X.XX, X.XX"
fn extract_user_count_from_header(output: &str) -> Option<u32> {
    let first_line = output.lines().next()?;

    // 查找 "N users" 或 "1 user" 模式
    if let Some(pos) = first_line.find(" user") {
        // 向前查找数字
        let before = &first_line[..pos];
        let parts: Vec<&str> = before.split(',').collect();
        if let Some(last_part) = parts.last() {
            let trimmed = last_part.trim();
            if let Ok(count) = trimmed.parse::<u32>() {
                return Some(count);
            }
        }
    }

    None
}

/// 计算格式化输出中的会话行数（不包括标题行和列标题行）
fn count_session_lines(output: &str, show_header: bool) -> usize {
    let lines: Vec<&str> = output.lines().collect();

    // 跳过标题行（如果显示）和列标题行
    let skip_count = if show_header { 2 } else { 1 };

    if lines.len() > skip_count {
        lines.len() - skip_count
    } else {
        0
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: w, Property 1: 用户数一致性**
    /// **Validates: Requirements 1.1, 1.2**
    ///
    /// 对于任意系统状态，标题中显示的用户数应等于会话列表的行数。
    /// 这验证了 w 命令输出的一致性：标题行中报告的用户数必须与实际显示的会话数匹配。
    #[test]
    fn prop_user_count_consistency(
        sessions in prop::collection::vec(valid_user_session(), 0..=10)
    ) {
        let session_count = sessions.len() as u32;

        // 创建系统信息，用户数设置为会话数
        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用标准格式，显示标题
        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &sessions);

        // 从标题行提取用户数
        let header_user_count = extract_user_count_from_header(&output);

        // 计算实际的会话行数
        let actual_session_count = count_session_lines(&output, true);

        // 验证标题中的用户数与会话行数一致
        prop_assert!(
            header_user_count.is_some(),
            "Failed to extract user count from header. Output:\n{}",
            output
        );

        let header_count = header_user_count.unwrap();

        prop_assert_eq!(
            header_count, session_count,
            "Header user count ({}) does not match expected session count ({}). Output:\n{}",
            header_count, session_count, output
        );

        prop_assert_eq!(
            actual_session_count as u32, session_count,
            "Actual session lines ({}) does not match expected session count ({}). Output:\n{}",
            actual_session_count, session_count, output
        );
    }

    /// **Feature: w, Property 1 (补充): 用户数一致性 - 显示 FROM 字段**
    /// **Validates: Requirements 1.1, 1.2, 4.1**
    ///
    /// 验证在显示 FROM 字段时，用户数一致性仍然成立。
    #[test]
    fn prop_user_count_consistency_with_from(
        sessions in prop::collection::vec(valid_user_session(), 0..=10)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用标准格式，显示标题和 FROM 字段
        let formatter = WFormatter::new(OutputFormat::Standard, true, true);
        let output = formatter.format(&system_info, &sessions);

        let header_user_count = extract_user_count_from_header(&output);
        let actual_session_count = count_session_lines(&output, true);

        prop_assert!(
            header_user_count.is_some(),
            "Failed to extract user count from header with FROM field. Output:\n{}",
            output
        );

        prop_assert_eq!(
            header_user_count.unwrap(), session_count,
            "Header user count does not match session count with FROM field"
        );

        prop_assert_eq!(
            actual_session_count as u32, session_count,
            "Actual session lines does not match session count with FROM field"
        );
    }

    /// **Feature: w, Property 1 (补充): 用户数一致性 - 短格式**
    /// **Validates: Requirements 1.1, 1.2, 3.1**
    ///
    /// 验证在短格式输出时，用户数一致性仍然成立。
    #[test]
    fn prop_user_count_consistency_short_format(
        sessions in prop::collection::vec(valid_user_session(), 0..=10)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式，显示标题
        let formatter = WFormatter::new(OutputFormat::Short, true, false);
        let output = formatter.format(&system_info, &sessions);

        let header_user_count = extract_user_count_from_header(&output);
        let actual_session_count = count_session_lines(&output, true);

        prop_assert!(
            header_user_count.is_some(),
            "Failed to extract user count from header in short format. Output:\n{}",
            output
        );

        prop_assert_eq!(
            header_user_count.unwrap(), session_count,
            "Header user count does not match session count in short format"
        );

        prop_assert_eq!(
            actual_session_count as u32, session_count,
            "Actual session lines does not match session count in short format"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 边界情况：零用户
    #[test]
    fn test_zero_users_consistency() {
        let sessions: Vec<UserSession> = vec![];
        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: 0,
            load_average: (0.5, 0.5, 0.5),
        };

        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &sessions);

        let header_count = extract_user_count_from_header(&output);
        let session_count = count_session_lines(&output, true);

        assert!(header_count.is_some(), "Should extract user count");
        assert_eq!(header_count.unwrap(), 0, "Header should show 0 users");
        assert_eq!(session_count, 0, "Should have 0 session lines");
    }

    /// 边界情况：单用户
    #[test]
    fn test_single_user_consistency() {
        let sessions = vec![UserSession {
            user: "testuser".to_string(),
            tty: "pts/0".to_string(),
            from: None,
            login_time: SystemTime::now(),
            idle: Duration::from_secs(60),
            jcpu: Duration::from_secs(1),
            pcpu: Duration::from_millis(500),
            what: "bash".to_string(),
        }];

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: 1,
            load_average: (0.5, 0.5, 0.5),
        };

        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &sessions);

        let header_count = extract_user_count_from_header(&output);
        let session_count = count_session_lines(&output, true);

        assert!(header_count.is_some(), "Should extract user count");
        assert_eq!(header_count.unwrap(), 1, "Header should show 1 user");
        assert_eq!(session_count, 1, "Should have 1 session line");
    }

    /// 边界情况：多用户
    #[test]
    fn test_multiple_users_consistency() {
        let sessions = vec![
            UserSession {
                user: "user1".to_string(),
                tty: "pts/0".to_string(),
                from: Some("192.168.1.1".to_string()),
                login_time: SystemTime::now(),
                idle: Duration::from_secs(60),
                jcpu: Duration::from_secs(1),
                pcpu: Duration::from_millis(500),
                what: "bash".to_string(),
            },
            UserSession {
                user: "user2".to_string(),
                tty: "pts/1".to_string(),
                from: None,
                login_time: SystemTime::now(),
                idle: Duration::from_secs(120),
                jcpu: Duration::from_secs(2),
                pcpu: Duration::from_millis(100),
                what: "vim".to_string(),
            },
            UserSession {
                user: "user3".to_string(),
                tty: "tty1".to_string(),
                from: Some("localhost".to_string()),
                login_time: SystemTime::now(),
                idle: Duration::from_secs(0),
                jcpu: Duration::from_secs(5),
                pcpu: Duration::from_secs(1),
                what: "top".to_string(),
            },
        ];

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(86400),
            users: 3,
            load_average: (1.0, 0.8, 0.6),
        };

        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &sessions);

        let header_count = extract_user_count_from_header(&output);
        let session_count = count_session_lines(&output, true);

        assert!(header_count.is_some(), "Should extract user count");
        assert_eq!(header_count.unwrap(), 3, "Header should show 3 users");
        assert_eq!(session_count, 3, "Should have 3 session lines");
    }

    /// 测试 extract_user_count_from_header 函数
    #[test]
    fn test_extract_user_count_from_header() {
        // 测试 "N users" 格式
        let header1 = " 10:30:45 up 2 days,  3:45,  5 users,  load average: 0.50, 0.50, 0.50";
        assert_eq!(extract_user_count_from_header(header1), Some(5));

        // 测试 "1 user" 格式
        let header2 = " 10:30:45 up 2 days,  3:45,  1 user,  load average: 0.50, 0.50, 0.50";
        assert_eq!(extract_user_count_from_header(header2), Some(1));

        // 测试 "0 users" 格式
        let header3 = " 10:30:45 up 2 days,  3:45,  0 users,  load average: 0.50, 0.50, 0.50";
        assert_eq!(extract_user_count_from_header(header3), Some(0));
    }
}
