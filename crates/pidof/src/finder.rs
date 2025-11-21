//! 进程查找核心逻辑
//! 
//! 使用 libproc V2 API 实现高性能进程查找

use crate::types::Config;
use crate::matcher;
use crate::filter;
use crate::output;
use libproc::v2::ProcInfo;

/// 执行进程查找
pub fn run(info: &ProcInfo, config: &Config) -> i32 {
    let mut all_pids = Vec::new();
    
    // 遍历所有程序名
    for program in &config.programs {
        let pids = find_pids_for_program(info, program, config);
        all_pids.extend(pids);
        
        // single-shot 模式：找到第一个就返回
        if config.single_shot && !all_pids.is_empty() {
            break;
        }
    }
    
    // 应用过滤器
    let filtered_pids = filter::apply_filters(&all_pids, config);
    
    // 输出结果
    if !filtered_pids.is_empty() {
        output::print_pids(&filtered_pids, config);
        0
    } else {
        1
    }
}

/// 查找匹配指定程序的所有PID
fn find_pids_for_program(info: &ProcInfo, program: &str, config: &Config) -> Vec<i32> {
    let mut pids = Vec::new();
    
    // 使用 V2 API 遍历所有进程
    let processes = match info.processes() {
        Ok(iter) => iter,
        Err(_) => return pids,
    };
    
    for process in processes {
        // 使用 matcher 检查是否匹配
        if matcher::matches(&process, program, config) {
            pids.push(process.pid());
            
            // single-shot 模式
            if config.single_shot {
                break;
            }
        }
    }
    
    // 按降序排列（从大到小），匹配系统 pidof 的行为
    pids.sort_by(|a, b| b.cmp(a));
    
    pids
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    
    #[test]
    fn test_find_init_process() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["systemd".to_string(), "init".to_string()],
            single_shot: false,
            check_root: false,
            quiet: true,  // quiet 模式避免输出
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let exit_code = run(&info, &config);
        // PID 1 (init/systemd) 应该存在
        assert_eq!(exit_code, 0);
    }
    
    #[test]
    fn test_find_nonexistent_process() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["nonexistent_program_xyz_12345".to_string()],
            single_shot: false,
            check_root: false,
            quiet: true,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let exit_code = run(&info, &config);
        // 不存在的进程应该返回 1
        assert_eq!(exit_code, 1);
    }
    
    #[test]
    fn test_find_with_single_shot() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["systemd".to_string()],
            single_shot: true,
            check_root: false,
            quiet: true,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        };
        
        let exit_code = run(&info, &config);
        assert_eq!(exit_code, 0);
    }
    
    #[test]
    fn test_find_pids_for_program() {
        let info = ProcInfo::new();
        let config = Config::default();
        
        // 查找 systemd/init
        let pids = find_pids_for_program(&info, "systemd", &config);
        
        // 应该至少找到 PID 1
        assert!(!pids.is_empty() || find_pids_for_program(&info, "init", &config).contains(&1));
    }
}