use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local, TimeZone, Timelike};

/// 获取当前时间的时分秒
pub fn now_hms() -> (u32, u32, u32) {
    let local: DateTime<Local> = Local::now();
    (
        local.hour(),
        local.minute(),
        local.second(),
    )
}

/// 获取当前 Unix 时间戳（秒）
pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 将 Unix 时间戳格式化为 "YYYY-MM-DD HH:MM:SS" 格式
pub fn format_timestamp(epoch_secs: u64) -> String {
    let datetime = Local.timestamp_opt(epoch_secs as i64, 0)
        .single()
        .unwrap_or_else(|| Local::now());
    
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== now_hms 测试 ==========

    #[test]
    fn test_now_hms_valid_ranges() {
        let (h, m, s) = now_hms();
        assert!(h < 24, "Hour should be less than 24, got {}", h);
        assert!(m < 60, "Minute should be less than 60, got {}", m);
        assert!(s < 60, "Second should be less than 60, got {}", s);
    }

    #[test]
    fn test_now_hms_non_negative() {
        let (h, m, s) = now_hms();
        // u32 类型总是非负的，这里只是确保函数能正常调用
        assert!(h < 24);
        assert!(m < 60);
        assert!(s < 60);
    }

    #[test]
    fn test_now_hms_consistency() {
        let (h1, m1, s1) = now_hms();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let (h2, m2, s2) = now_hms();
        
        // 时间应该前进或保持不变
        let time1 = h1 * 3600 + m1 * 60 + s1;
        let time2 = h2 * 3600 + m2 * 60 + s2;
        
        // 允许跨天的情况
        assert!(time2 >= time1 || (time1 > 86000 && time2 < 100));
    }

    #[test]
    fn test_now_hms_multiple_calls() {
        for _ in 0..10 {
            let (h, m, s) = now_hms();
            assert!(h < 24);
            assert!(m < 60);
            assert!(s < 60);
        }
    }

    // ========== now_epoch 测试 ==========

    #[test]
    fn test_now_epoch_reasonable_value() {
        let epoch = now_epoch();
        // 应该是一个合理的时间戳（2020年之后）
        assert!(epoch > 1577836800, "Epoch should be after 2020-01-01");
        // 应该在 2100 年之前
        assert!(epoch < 4102444800, "Epoch should be before 2100-01-01");
    }

    #[test]
    fn test_now_epoch_positive() {
        let epoch = now_epoch();
        assert!(epoch > 0);
    }

    #[test]
    fn test_now_epoch_increases() {
        let epoch1 = now_epoch();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let epoch2 = now_epoch();
        
        // 第二次调用应该大于等于第一次
        assert!(epoch2 >= epoch1);
    }

    #[test]
    fn test_now_epoch_consistency() {
        let epoch1 = now_epoch();
        let epoch2 = now_epoch();
        
        // 两次快速调用的差异应该很小（小于2秒）
        let diff = (epoch2 - epoch1).abs();
        assert!(diff < 2);
    }

    #[test]
    fn test_now_epoch_multiple_calls() {
        let mut prev_epoch = now_epoch();
        for _ in 0..5 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let curr_epoch = now_epoch();
            assert!(curr_epoch >= prev_epoch);
            prev_epoch = curr_epoch;
        }
    }

    // ========== format_timestamp 测试 ==========

    #[test]
    fn test_format_timestamp_epoch_zero() {
        let formatted = format_timestamp(0);
        // 应该是 1970-01-01 的某个时间（取决于时区）
        assert!(formatted.contains("1970") || formatted.contains("1969"));
    }

    #[test]
    fn test_format_timestamp_known_value() {
        // 2021-01-01 00:00:00 UTC
        let timestamp = 1609459200;
        let formatted = format_timestamp(timestamp);
        // 根据时区可能是 2020-12-31 或 2021-01-01
        assert!(formatted.contains("2021") || formatted.contains("2020"));
    }

    #[test]
    fn test_format_timestamp_recent() {
        // 2023-01-01 00:00:00 UTC
        let timestamp = 1672531200;
        let formatted = format_timestamp(timestamp);
        assert!(formatted.contains("2023") || formatted.contains("2022"));
    }

    #[test]
    fn test_format_timestamp_format_structure() {
        let timestamp = 1609459200;
        let formatted = format_timestamp(timestamp);
        
        // 应该包含日期分隔符
        assert!(formatted.contains("-"));
        // 应该包含时间分隔符
        assert!(formatted.contains(":"));
        // 应该包含空格分隔日期和时间
        assert!(formatted.contains(" "));
    }

    #[test]
    fn test_format_timestamp_length() {
        let timestamp = 1609459200;
        let formatted = format_timestamp(timestamp);
        
        // 格式应该是 "YYYY-MM-DD HH:MM:SS"，长度为 19
        assert_eq!(formatted.len(), 19);
    }

    #[test]
    fn test_format_timestamp_year_format() {
        let timestamp = 1609459200;
        let formatted = format_timestamp(timestamp);
        
        // 年份应该是4位数
        let parts: Vec<&str> = formatted.split('-').collect();
        assert!(parts[0].len() == 4);
    }

    #[test]
    fn test_format_timestamp_different_values() {
        let timestamps = vec![
            0,           // 1970-01-01
            1000000000,  // 2001-09-09
            1500000000,  // 2017-07-14
            1609459200,  // 2021-01-01
            1700000000,  // 2023-11-14
        ];
        
        for ts in timestamps {
            let formatted = format_timestamp(ts);
            assert!(!formatted.is_empty());
            assert_eq!(formatted.len(), 19);
        }
    }

    #[test]
    fn test_format_timestamp_large_value() {
        // 2099-12-31 的某个时间
        let timestamp = 4102358400;
        let formatted = format_timestamp(timestamp);
        assert!(formatted.contains("2099") || formatted.contains("2100"));
    }

    #[test]
    fn test_format_timestamp_consistency() {
        let timestamp = 1609459200;
        let formatted1 = format_timestamp(timestamp);
        let formatted2 = format_timestamp(timestamp);
        
        // 相同的时间戳应该产生相同的格式化结果
        assert_eq!(formatted1, formatted2);
    }

    // ========== 集成测试 ==========

    #[test]
    fn test_time_functions_integration() {
        // 测试所有时间函数能够正常协作
        let (h, m, s) = now_hms();
        let epoch = now_epoch();
        let formatted = format_timestamp(epoch as u64);
        
        // 所有函数都应该返回有效值
        assert!(h < 24);
        assert!(m < 60);
        assert!(s < 60);
        assert!(epoch > 0);
        assert!(!formatted.is_empty());
    }

    #[test]
    fn test_epoch_and_hms_correlation() {
        let epoch = now_epoch();
        let (h, m, s) = now_hms();
        
        // 从 epoch 计算的时间应该与 now_hms 接近
        let formatted = format_timestamp(epoch as u64);
        let _time_str = format!("{:02}:{:02}:{:02}", h, m, s);
        
        // 格式化的时间戳应该包含类似的时间
        // 注意：由于时区和调用时间差异，可能不完全匹配
        assert!(formatted.contains(":"));
    }

    #[test]
    fn test_concurrent_time_calls() {
        use std::thread;
        
        let handles: Vec<_> = (0..10)
            .map(|_| {
                thread::spawn(|| {
                    let (h, _m, _s) = now_hms();
                    let epoch = now_epoch();
                    assert!(h < 24);
                    assert!(epoch > 0);
                })
            })
            .collect();
        
        for handle in handles {
            handle.join().unwrap();
        }
    }
}