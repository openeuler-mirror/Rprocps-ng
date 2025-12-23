//! 输出格式化

use crate::config::Config;

/// 打印PID列表
pub fn print_pids(pids: &[i32], config: &Config) {
    if config.quiet {
        return;
    }

    let output = pids
        .iter()
        .map(|pid| pid.to_string())
        .collect::<Vec<_>>()
        .join(&config.separator);

    println!("{output}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_print_pids_default_separator() {
        let pids = vec![1, 2, 3];
        let config = Config {
            programs: vec![],
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            lightweight: false,
            separator: " ".to_string(),
            help: false,
            version: false,
        };

        // 这个测试只是确保不会 panic
        // 实际输出会打印到 stdout
        print_pids(&pids, &config);
    }

    #[test]
    fn test_print_pids_custom_separator() {
        let pids = vec![1, 2, 3];
        let config = Config {
            programs: vec![],
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            lightweight: false,
            separator: ",".to_string(),
            help: false,
            version: false,
        };

        print_pids(&pids, &config);
    }

    #[test]
    fn test_print_pids_quiet_mode() {
        let pids = vec![1, 2, 3];
        let config = Config {
            programs: vec![],
            single_shot: false,
            check_root: false,
            quiet: true, // quiet 模式
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            lightweight: false,
            separator: " ".to_string(),
            help: false,
            version: false,
        };

        // quiet 模式下不应该有输出
        print_pids(&pids, &config);
    }
}
