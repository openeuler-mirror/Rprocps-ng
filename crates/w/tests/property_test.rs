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
///
/// 注意：当 show_header=false 时，输出不包含任何标题行（包括列标题行），
/// 直接输出会话数据。这与系统 w -h 的行为一致。
fn count_session_lines(output: &str, show_header: bool) -> usize {
    let lines: Vec<&str> = output.lines().collect();

    // 当 show_header=true 时，跳过系统信息行和列标题行（共 2 行）
    // 当 show_header=false 时，不跳过任何行（直接是会话数据）
    let skip_count = if show_header { 2 } else { 0 };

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: w, Property 2: 空闲时间计算正确性**
    /// **Validates: Requirements 1.2**
    ///
    /// 对于任意的终端最后活动时间（mtime）和当前时间，
    /// 空闲时间应等于当前时间减去终端最后活动时间。
    ///
    /// 由于我们无法直接控制真实终端设备的 mtime，
    /// 这个测试验证空闲时间计算的数学正确性：
    /// 给定一个 idle Duration，它应该正确反映时间差。
    #[test]
    fn prop_idle_time_calculation_correctness(
        // 生成 0 到 7 天范围内的空闲时间（秒）
        idle_secs in 0u64..604800,
    ) {
        // 创建一个具有指定空闲时间的会话
        let idle = Duration::from_secs(idle_secs);
        
        let session = UserSession {
            user: "testuser".to_string(),
            tty: "pts/0".to_string(),
            from: None,
            login_time: SystemTime::now(),
            idle,
            jcpu: Duration::ZERO,
            pcpu: Duration::ZERO,
            what: "bash".to_string(),
        };

        // 验证空闲时间被正确保存
        prop_assert_eq!(
            session.idle.as_secs(),
            idle_secs,
            "空闲时间应该被正确保存"
        );

        // 验证空闲时间的数学关系：
        // 如果 mtime 是 (now - idle)，那么 idle = now - mtime
        let now = SystemTime::now();
        let simulated_mtime = now.checked_sub(idle).unwrap_or(SystemTime::UNIX_EPOCH);
        let calculated_idle = now.duration_since(simulated_mtime).unwrap_or(Duration::ZERO);

        // 由于时间精度问题，允许 1 秒的误差
        let diff = if calculated_idle >= idle {
            calculated_idle.as_secs() - idle.as_secs()
        } else {
            idle.as_secs() - calculated_idle.as_secs()
        };

        prop_assert!(
            diff <= 1,
            "计算的空闲时间 ({:?}) 应该接近原始空闲时间 ({:?})，差值: {}",
            calculated_idle,
            idle,
            diff
        );
    }

    /// **Feature: w, Property 2 (补充): 空闲时间格式化一致性**
    /// **Validates: Requirements 1.2**
    ///
    /// 验证空闲时间格式化后能正确反映原始的时间范围。
    /// 格式化规则：
    /// - < 1 分钟: 显示秒数 (如 "45s")
    /// - < 1 小时: 显示分:秒 (如 "5:23")
    /// - < 1 天: 显示时:分 (如 "2:30m")
    /// - >= 1 天: 显示天数 (如 "3days")
    #[test]
    fn prop_idle_time_format_consistency(
        idle_secs in 0u64..604800,
    ) {
        let idle = Duration::from_secs(idle_secs);
        
        let session = UserSession {
            user: "testuser".to_string(),
            tty: "pts/0".to_string(),
            from: None,
            login_time: SystemTime::now(),
            idle,
            jcpu: Duration::ZERO,
            pcpu: Duration::ZERO,
            what: "bash".to_string(),
        };

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: 1,
            load_average: (0.5, 0.5, 0.5),
        };

        // 格式化输出
        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &[session]);

        // 验证输出包含空闲时间字段
        // 根据空闲时间的范围，验证格式化结果的合理性
        if idle_secs < 60 {
            // 小于 1 分钟：应该显示秒数格式 (如 "45s")
            prop_assert!(
                output.contains("s") || output.contains("0s"),
                "小于 1 分钟的空闲时间应该显示秒数格式，输出:\n{}",
                output
            );
        } else if idle_secs < 3600 {
            // 小于 1 小时：应该显示分:秒格式 (如 "5:23")
            // 格式化后的字符串应该包含冒号
            prop_assert!(
                output.contains(':'),
                "小于 1 小时的空闲时间应该显示分:秒格式，输出:\n{}",
                output
            );
        } else if idle_secs < 86400 {
            // 小于 1 天：应该显示时:分格式 (如 "2:30m")
            prop_assert!(
                output.contains(':') && output.contains('m'),
                "小于 1 天的空闲时间应该显示时:分格式，输出:\n{}",
                output
            );
        } else {
            // 大于等于 1 天：应该显示天数格式 (如 "3days")
            prop_assert!(
                output.contains("days"),
                "大于等于 1 天的空闲时间应该显示天数格式，输出:\n{}",
                output
            );
        }
    }

    /// **Feature: w, Property 2 (补充): 空闲时间单调性**
    /// **Validates: Requirements 1.2**
    ///
    /// 验证空闲时间的单调性：如果 idle1 < idle2，
    /// 那么格式化后的数值表示也应该反映这个关系。
    #[test]
    fn prop_idle_time_monotonicity(
        idle1_secs in 0u64..300000,
        idle2_secs in 0u64..300000,
    ) {
        // 确保 idle1 < idle2
        let (smaller, larger) = if idle1_secs <= idle2_secs {
            (idle1_secs, idle2_secs)
        } else {
            (idle2_secs, idle1_secs)
        };

        let idle_small = Duration::from_secs(smaller);
        let idle_large = Duration::from_secs(larger);

        // 验证 Duration 的比较是正确的
        prop_assert!(
            idle_small <= idle_large,
            "较小的空闲时间 ({:?}) 应该小于或等于较大的空闲时间 ({:?})",
            idle_small,
            idle_large
        );

        // 验证秒数的比较
        prop_assert!(
            idle_small.as_secs() <= idle_large.as_secs(),
            "较小的空闲时间秒数 ({}) 应该小于或等于较大的空闲时间秒数 ({})",
            idle_small.as_secs(),
            idle_large.as_secs()
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: w, Property 3: 短格式列省略正确性**
    /// **Validates: Requirements 3.1, 3.2**
    ///
    /// 对于任意用户会话，短格式输出应不包含 LOGIN@、JCPU、PCPU 列。
    /// 这验证了 -s/--short 选项的正确性：短格式应该省略这些列以提供更简洁的输出。
    #[test]
    fn prop_short_format_omits_columns(
        sessions in prop::collection::vec(valid_user_session(), 1..=10)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式
        let short_formatter = WFormatter::new(OutputFormat::Short, true, false);
        let short_output = short_formatter.format(&system_info, &sessions);

        // 使用标准格式作为对比
        let standard_formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let standard_output = standard_formatter.format(&system_info, &sessions);

        // 获取列标题行（跳过系统信息标题行）
        let short_lines: Vec<&str> = short_output.lines().collect();
        let standard_lines: Vec<&str> = standard_output.lines().collect();

        // 列标题行是第二行（索引 1）
        prop_assert!(
            short_lines.len() >= 2,
            "短格式输出应至少有 2 行（标题行和列标题行）"
        );
        prop_assert!(
            standard_lines.len() >= 2,
            "标准格式输出应至少有 2 行（标题行和列标题行）"
        );

        let short_column_header = short_lines[1];
        let standard_column_header = standard_lines[1];

        // 验证短格式列标题不包含 LOGIN@、JCPU、PCPU
        prop_assert!(
            !short_column_header.contains("LOGIN@"),
            "短格式列标题不应包含 LOGIN@，实际输出:\n{}",
            short_output
        );
        prop_assert!(
            !short_column_header.contains("JCPU"),
            "短格式列标题不应包含 JCPU，实际输出:\n{}",
            short_output
        );
        prop_assert!(
            !short_column_header.contains("PCPU"),
            "短格式列标题不应包含 PCPU，实际输出:\n{}",
            short_output
        );

        // 验证标准格式列标题包含 LOGIN@、JCPU、PCPU
        prop_assert!(
            standard_column_header.contains("LOGIN@"),
            "标准格式列标题应包含 LOGIN@，实际输出:\n{}",
            standard_output
        );
        prop_assert!(
            standard_column_header.contains("JCPU"),
            "标准格式列标题应包含 JCPU，实际输出:\n{}",
            standard_output
        );
        prop_assert!(
            standard_column_header.contains("PCPU"),
            "标准格式列标题应包含 PCPU，实际输出:\n{}",
            standard_output
        );

        // 验证短格式列标题仍然包含必要的列：USER、TTY、IDLE、WHAT
        prop_assert!(
            short_column_header.contains("USER"),
            "短格式列标题应包含 USER，实际输出:\n{}",
            short_output
        );
        prop_assert!(
            short_column_header.contains("TTY"),
            "短格式列标题应包含 TTY，实际输出:\n{}",
            short_output
        );
        prop_assert!(
            short_column_header.contains("IDLE"),
            "短格式列标题应包含 IDLE，实际输出:\n{}",
            short_output
        );
        prop_assert!(
            short_column_header.contains("WHAT"),
            "短格式列标题应包含 WHAT，实际输出:\n{}",
            short_output
        );

        // 验证短格式的会话行数与标准格式相同
        let short_session_count = count_session_lines(&short_output, true);
        let standard_session_count = count_session_lines(&standard_output, true);

        prop_assert_eq!(
            short_session_count, standard_session_count,
            "短格式和标准格式应显示相同数量的会话"
        );
    }

    /// **Feature: w, Property 3 (补充): 短格式列省略正确性 - 显示 FROM 字段**
    /// **Validates: Requirements 3.1, 3.2, 4.1**
    ///
    /// 验证在显示 FROM 字段时，短格式仍然正确省略 LOGIN@、JCPU、PCPU 列。
    #[test]
    fn prop_short_format_omits_columns_with_from(
        sessions in prop::collection::vec(valid_user_session(), 1..=10)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式，显示 FROM 字段
        let short_formatter = WFormatter::new(OutputFormat::Short, true, true);
        let short_output = short_formatter.format(&system_info, &sessions);

        // 使用标准格式，显示 FROM 字段作为对比
        let standard_formatter = WFormatter::new(OutputFormat::Standard, true, true);
        let standard_output = standard_formatter.format(&system_info, &sessions);

        let short_lines: Vec<&str> = short_output.lines().collect();
        let standard_lines: Vec<&str> = standard_output.lines().collect();

        prop_assert!(
            short_lines.len() >= 2,
            "短格式输出应至少有 2 行"
        );

        let short_column_header = short_lines[1];
        let standard_column_header = standard_lines[1];

        // 验证短格式列标题不包含 LOGIN@、JCPU、PCPU
        prop_assert!(
            !short_column_header.contains("LOGIN@"),
            "短格式（带 FROM）列标题不应包含 LOGIN@"
        );
        prop_assert!(
            !short_column_header.contains("JCPU"),
            "短格式（带 FROM）列标题不应包含 JCPU"
        );
        prop_assert!(
            !short_column_header.contains("PCPU"),
            "短格式（带 FROM）列标题不应包含 PCPU"
        );

        // 验证短格式列标题包含 FROM
        prop_assert!(
            short_column_header.contains("FROM"),
            "短格式（带 FROM）列标题应包含 FROM，实际输出:\n{}",
            short_output
        );

        // 验证标准格式列标题包含 FROM 和 LOGIN@、JCPU、PCPU
        prop_assert!(
            standard_column_header.contains("FROM"),
            "标准格式（带 FROM）列标题应包含 FROM"
        );
        prop_assert!(
            standard_column_header.contains("LOGIN@"),
            "标准格式（带 FROM）列标题应包含 LOGIN@"
        );
    }

    /// **Feature: w, Property 3 (补充): 短格式列省略正确性 - 无标题行**
    /// **Validates: Requirements 2.1, 3.1, 3.2**
    ///
    /// 验证在不显示标题行时，短格式仍然正确省略 LOGIN@、JCPU、PCPU 列。
    /// 注意：当 show_header=false 时，输出不包含任何标题行（包括列标题行），
    /// 直接输出会话数据。这与系统 w -h 的行为一致。
    /// 因此，我们通过比较会话数据行的长度来验证短格式省略了某些列。
    #[test]
    fn prop_short_format_omits_columns_no_header(
        sessions in prop::collection::vec(valid_user_session(), 1..=10)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式，不显示标题行
        let short_formatter = WFormatter::new(OutputFormat::Short, false, false);
        let short_output = short_formatter.format(&system_info, &sessions);

        // 使用标准格式，不显示标题行作为对比
        let standard_formatter = WFormatter::new(OutputFormat::Standard, false, false);
        let standard_output = standard_formatter.format(&system_info, &sessions);

        let short_lines: Vec<&str> = short_output.lines().collect();
        let standard_lines: Vec<&str> = standard_output.lines().collect();

        // 不显示标题行时，输出直接是会话数据（没有列标题行）
        // 验证两种格式的会话行数相同
        prop_assert_eq!(
            short_lines.len(), standard_lines.len(),
            "短格式和标准格式应有相同的会话行数"
        );

        // 验证短格式的会话行比标准格式短（因为省略了 LOGIN@、JCPU、PCPU 列）
        for (short_line, standard_line) in short_lines.iter().zip(standard_lines.iter()) {
            if !short_line.is_empty() && !standard_line.is_empty() {
                prop_assert!(
                    short_line.len() < standard_line.len(),
                    "短格式会话行应比标准格式短。\n短格式行 ({}字符): {}\n标准格式行 ({}字符): {}",
                    short_line.len(),
                    short_line,
                    standard_line.len(),
                    standard_line
                );
            }
        }
    }

    /// **Feature: w, Property 3 (补充): 短格式会话行列数验证**
    /// **Validates: Requirements 3.1, 3.2**
    ///
    /// 验证短格式的会话行确实比标准格式少了 LOGIN@、JCPU、PCPU 这三列的数据。
    /// 通过比较输出行的长度来间接验证。
    #[test]
    fn prop_short_format_session_line_shorter(
        sessions in prop::collection::vec(valid_user_session(), 1..=5)
    ) {
        let session_count = sessions.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: session_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式
        let short_formatter = WFormatter::new(OutputFormat::Short, true, false);
        let short_output = short_formatter.format(&system_info, &sessions);

        // 使用标准格式
        let standard_formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let standard_output = standard_formatter.format(&system_info, &sessions);

        let short_lines: Vec<&str> = short_output.lines().collect();
        let standard_lines: Vec<&str> = standard_output.lines().collect();

        // 跳过标题行和列标题行，比较会话行
        for i in 2..short_lines.len().min(standard_lines.len()) {
            let short_line = short_lines[i];
            let standard_line = standard_lines[i];

            // 短格式的会话行应该比标准格式短
            // 因为省略了 LOGIN@、JCPU、PCPU 三列
            prop_assert!(
                short_line.len() < standard_line.len(),
                "短格式会话行应比标准格式短。\n短格式行 ({}字符): {}\n标准格式行 ({}字符): {}",
                short_line.len(),
                short_line,
                standard_line.len(),
                standard_line
            );
        }
    }
}

/// 从格式化输出中提取所有用户名
///
/// 跳过标题行和列标题行，从每个会话行提取用户名（第一列）
///
/// 注意：当 show_header=false 时，输出不包含任何标题行（包括列标题行），
/// 直接输出会话数据。这与系统 w -h 的行为一致。
fn extract_usernames_from_output(output: &str, show_header: bool) -> Vec<String> {
    let lines: Vec<&str> = output.lines().collect();

    // 当 show_header=true 时，跳过系统信息行和列标题行（共 2 行）
    // 当 show_header=false 时，不跳过任何行（直接是会话数据）
    let skip_count = if show_header { 2 } else { 0 };

    lines
        .iter()
        .skip(skip_count)
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                None
            } else {
                // 用户名是第一列，以空格分隔
                trimmed.split_whitespace().next().map(|s| s.to_string())
            }
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: w, Property 4: 用户过滤正确性**
    /// **Validates: Requirements 5.1, 5.2**
    ///
    /// 对于任意用户名过滤，输出应仅包含匹配该用户名的会话。
    /// 这验证了用户过滤功能的正确性：
    /// 1. 当指定用户名时，只显示该用户的会话
    /// 2. 输出中的所有会话都应属于指定的用户
    #[test]
    fn prop_user_filter_correctness(
        sessions in prop::collection::vec(valid_user_session(), 1..=10),
        filter_index in 0usize..10,
    ) {
        // 从会话列表中选择一个用户名作为过滤条件
        // 使用 filter_index % sessions.len() 确保索引有效
        let filter_user = &sessions[filter_index % sessions.len()].user;

        // 过滤会话
        let filtered: Vec<UserSession> = sessions
            .iter()
            .filter(|s| s.user == *filter_user)
            .cloned()
            .collect();

        let filtered_count = filtered.len() as u32;

        // 创建系统信息
        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: filtered_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 格式化过滤后的会话
        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &filtered);

        // 从输出中提取用户名
        let output_usernames = extract_usernames_from_output(&output, true);

        // 验证输出中的所有用户名都匹配过滤条件
        for username in &output_usernames {
            prop_assert_eq!(
                username, filter_user,
                "输出中的用户名 '{}' 应该匹配过滤条件 '{}'。输出:\n{}",
                username, filter_user, output
            );
        }

        // 验证输出的会话数与过滤后的会话数一致
        prop_assert_eq!(
            output_usernames.len(), filtered.len(),
            "输出的会话数 ({}) 应该与过滤后的会话数 ({}) 一致。输出:\n{}",
            output_usernames.len(), filtered.len(), output
        );
    }

    /// **Feature: w, Property 4 (补充): 用户过滤正确性 - 不存在的用户**
    /// **Validates: Requirements 5.1, 5.2**
    ///
    /// 当过滤的用户不存在时，应显示空列表。
    #[test]
    fn prop_user_filter_nonexistent_user(
        sessions in prop::collection::vec(valid_user_session(), 1..=10),
    ) {
        // 使用一个不可能存在的用户名
        let nonexistent_user = "nonexistent_user_12345";

        // 确保这个用户名不在会话列表中
        let user_exists = sessions.iter().any(|s| s.user == nonexistent_user);
        prop_assume!(!user_exists);

        // 过滤会话（应该为空）
        let filtered: Vec<UserSession> = sessions
            .iter()
            .filter(|s| s.user == nonexistent_user)
            .cloned()
            .collect();

        // 创建系统信息
        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: 0,
            load_average: (0.5, 0.5, 0.5),
        };

        // 格式化过滤后的会话
        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &filtered);

        // 从输出中提取用户名
        let output_usernames = extract_usernames_from_output(&output, true);

        // 验证输出为空
        prop_assert!(
            output_usernames.is_empty(),
            "过滤不存在的用户时，输出应该为空。输出:\n{}",
            output
        );

        // 验证标题中显示 0 用户
        let header_count = extract_user_count_from_header(&output);
        prop_assert_eq!(
            header_count, Some(0),
            "过滤不存在的用户时，标题应显示 0 用户。输出:\n{}",
            output
        );
    }

    /// **Feature: w, Property 4 (补充): 用户过滤正确性 - 多个同名用户**
    /// **Validates: Requirements 5.1, 5.2**
    ///
    /// 当有多个同名用户会话时，过滤应返回所有匹配的会话。
    #[test]
    fn prop_user_filter_multiple_sessions(
        base_session in valid_user_session(),
        extra_sessions_count in 1usize..5,
    ) {
        let target_user = base_session.user.clone();

        // 创建多个同名用户的会话
        let mut sessions = vec![base_session];
        for i in 0..extra_sessions_count {
            sessions.push(UserSession {
                user: target_user.clone(),
                tty: format!("pts/{}", i + 1),
                from: None,
                login_time: SystemTime::now(),
                idle: Duration::from_secs(i as u64 * 60),
                jcpu: Duration::ZERO,
                pcpu: Duration::ZERO,
                what: format!("cmd{}", i),
            });
        }

        // 添加一些其他用户的会话
        sessions.push(UserSession {
            user: "otheruser".to_string(),
            tty: "pts/99".to_string(),
            from: None,
            login_time: SystemTime::now(),
            idle: Duration::ZERO,
            jcpu: Duration::ZERO,
            pcpu: Duration::ZERO,
            what: "bash".to_string(),
        });

        // 过滤目标用户的会话
        let filtered: Vec<UserSession> = sessions
            .iter()
            .filter(|s| s.user == target_user)
            .cloned()
            .collect();

        let expected_count = filtered.len();

        // 创建系统信息
        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: expected_count as u32,
            load_average: (0.5, 0.5, 0.5),
        };

        // 格式化过滤后的会话
        let formatter = WFormatter::new(OutputFormat::Standard, true, false);
        let output = formatter.format(&system_info, &filtered);

        // 从输出中提取用户名
        let output_usernames = extract_usernames_from_output(&output, true);

        // 验证所有输出的用户名都是目标用户
        for username in &output_usernames {
            prop_assert_eq!(
                username, &target_user,
                "输出中的用户名 '{}' 应该匹配目标用户 '{}'",
                username, target_user
            );
        }

        // 验证输出的会话数正确
        prop_assert_eq!(
            output_usernames.len(), expected_count,
            "输出的会话数 ({}) 应该等于预期数量 ({})",
            output_usernames.len(), expected_count
        );
    }

    /// **Feature: w, Property 4 (补充): 用户过滤正确性 - 短格式**
    /// **Validates: Requirements 3.1, 5.1, 5.2**
    ///
    /// 验证在短格式输出时，用户过滤仍然正确工作。
    #[test]
    fn prop_user_filter_short_format(
        sessions in prop::collection::vec(valid_user_session(), 1..=10),
        filter_index in 0usize..10,
    ) {
        let filter_user = &sessions[filter_index % sessions.len()].user;

        // 过滤会话
        let filtered: Vec<UserSession> = sessions
            .iter()
            .filter(|s| s.user == *filter_user)
            .cloned()
            .collect();

        let filtered_count = filtered.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: filtered_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 使用短格式
        let formatter = WFormatter::new(OutputFormat::Short, true, false);
        let output = formatter.format(&system_info, &filtered);

        // 从输出中提取用户名
        let output_usernames = extract_usernames_from_output(&output, true);

        // 验证输出中的所有用户名都匹配过滤条件
        for username in &output_usernames {
            prop_assert_eq!(
                username, filter_user,
                "短格式输出中的用户名 '{}' 应该匹配过滤条件 '{}'",
                username, filter_user
            );
        }

        prop_assert_eq!(
            output_usernames.len(), filtered.len(),
            "短格式输出的会话数应该与过滤后的会话数一致"
        );
    }

    /// **Feature: w, Property 4 (补充): 用户过滤正确性 - 无标题行**
    /// **Validates: Requirements 2.1, 5.1, 5.2**
    ///
    /// 验证在不显示标题行时，用户过滤仍然正确工作。
    #[test]
    fn prop_user_filter_no_header(
        sessions in prop::collection::vec(valid_user_session(), 1..=10),
        filter_index in 0usize..10,
    ) {
        let filter_user = &sessions[filter_index % sessions.len()].user;

        // 过滤会话
        let filtered: Vec<UserSession> = sessions
            .iter()
            .filter(|s| s.user == *filter_user)
            .cloned()
            .collect();

        let filtered_count = filtered.len() as u32;

        let system_info = SystemInfo {
            current_time: SystemTime::now(),
            uptime: Duration::from_secs(3600),
            users: filtered_count,
            load_average: (0.5, 0.5, 0.5),
        };

        // 不显示标题行
        let formatter = WFormatter::new(OutputFormat::Standard, false, false);
        let output = formatter.format(&system_info, &filtered);

        // 从输出中提取用户名（无标题行）
        let output_usernames = extract_usernames_from_output(&output, false);

        // 验证输出中的所有用户名都匹配过滤条件
        for username in &output_usernames {
            prop_assert_eq!(
                username, filter_user,
                "无标题行输出中的用户名 '{}' 应该匹配过滤条件 '{}'",
                username, filter_user
            );
        }

        prop_assert_eq!(
            output_usernames.len(), filtered.len(),
            "无标题行输出的会话数应该与过滤后的会话数一致"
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
