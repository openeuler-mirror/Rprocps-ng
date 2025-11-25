//! 共享类型定义

use std::collections::HashSet;

/// pidof 配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 要查找的程序名列表
    pub programs: Vec<String>,
    
    /// 只返回一个PID
    pub single_shot: bool,
    
    /// 只返回与pidof相同根目录的进程
    pub check_root: bool,
    
    /// 安静模式
    pub quiet: bool,
    
    /// 显示工作线程
    pub with_workers: bool,
    
    /// 匹配脚本
    pub scripts: bool,
    
    /// 要忽略的PID集合
    pub omit_pids: HashSet<i32>,
    
    /// 输出分隔符
    pub separator: String,
    
    /// 显示帮助
    pub help: bool,
    
    /// 显示版本
    pub version: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            programs: Vec::new(),
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.programs.is_empty());
        assert!(!config.single_shot);
        assert!(!config.quiet);
        assert_eq!(config.separator, " ");
    }
    
    #[test]
    fn test_config_clone() {
        let mut config = Config::default();
        config.programs.push("test".to_string());
        config.single_shot = true;
        
        let cloned = config.clone();
        assert_eq!(cloned.programs, config.programs);
        assert_eq!(cloned.single_shot, config.single_shot);
    }
}