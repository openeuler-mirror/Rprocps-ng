//! 进程过滤逻辑

use crate::types::Config;
use std::fs;

/// 应用所有过滤器
pub fn apply_filters(pids: &[i32], config: &Config) -> Vec<i32> {
    let mut filtered = pids.to_vec();
    
    // 1. 过滤要忽略的PID
    if !config.omit_pids.is_empty() {
        filtered.retain(|pid| !config.omit_pids.contains(pid));
    }
    
    // 2. 过滤不同根目录的进程（-c 选项）
    if config.check_root {
        let self_root = read_self_root();
        filtered.retain(|&pid| {
            if let Some(proc_root) = read_process_root(pid) {
                self_root.as_ref().map_or(false, |sr| sr == &proc_root)
            } else {
                false
            }
        });
    }
    
    // 3. single-shot 模式：只保留第一个
    if config.single_shot && !filtered.is_empty() {
        filtered.truncate(1);
    }
    
    filtered
}

/// 读取当前进程的根目录
fn read_self_root() -> Option<String> {
    fs::read_link("/proc/self/root")
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}

/// 读取指定进程的根目录
fn read_process_root(pid: i32) -> Option<String> {
    fs::read_link(format!("/proc/{}/root", pid))
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    
    #[test]
    fn test_apply_filters_no_filters() {
        let pids = vec![1, 2, 3, 4, 5];
        let config = Config::default();
        
        let filtered = apply_filters(&pids, &config);
        assert_eq!(filtered, pids);
    }
    
    #[test]
    fn test_apply_filters_omit_pids() {
        let pids = vec![1, 2, 3, 4, 5];
        let mut omit_pids = HashSet::new();
        omit_pids.insert(2);
        omit_pids.insert(4);
        
        let config = Config {
            programs: vec![],
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids,
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let filtered = apply_filters(&pids, &config);
        assert_eq!(filtered, vec![1, 3, 5]);
    }
    
    #[test]
    fn test_apply_filters_single_shot() {
        let pids = vec![1, 2, 3, 4, 5];
        let config = Config {
            programs: vec![],
            single_shot: true,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let filtered = apply_filters(&pids, &config);
        assert_eq!(filtered, vec![1]);
    }
    
    #[test]
    fn test_apply_filters_combined() {
        let pids = vec![1, 2, 3, 4, 5];
        let mut omit_pids = HashSet::new();
        omit_pids.insert(1);
        
        let config = Config {
            programs: vec![],
            single_shot: true,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids,
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let filtered = apply_filters(&pids, &config);
        // 先过滤掉 1，然后 single-shot 只保留第一个（2）
        assert_eq!(filtered, vec![2]);
    }
    
    #[test]
    fn test_read_self_root() {
        let root = read_self_root();
        // 通常应该能读取到根目录
        assert!(root.is_some());
        if let Some(r) = root {
            // 通常是 /
            assert!(!r.is_empty());
        }
    }
}