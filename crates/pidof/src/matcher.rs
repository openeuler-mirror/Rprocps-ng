//! 进程名匹配逻辑
//! 
//! 使用 libproc V2 API 的类型安全接口

use crate::types::Config;
use libproc::v2::{Process, items::*};
use std::path::Path;

/// 判断进程是否匹配指定的程序名
pub fn matches(process: &Process, program: &str, config: &Config) -> bool {
    // 1. 匹配 comm（使用 V2 API）
    if let Some(comm) = process.try_get::<Comm>() {
        if matches_comm(program, &comm) {
            return true;
        }
    }
    
    // 2. 匹配 exe（使用 V2 API 的 Exe Item）
    if let Some(exe) = process.try_get::<Exe>() {
        if matches_exe(program, &exe) {
            return true;
        }
    }
    
    // 3. 如果启用了 -x 选项，匹配脚本
    if config.scripts {
        if let Some(cmdline) = process.try_get::<Cmdline>() {
            if matches_script(program, &cmdline) {
                return true;
            }
        }
    }
    
    false
}

/// 匹配 comm 字段
fn matches_comm(program: &str, comm: &str) -> bool {
    // 精确匹配
    if program == comm {
        return true;
    }
    
    // basename 匹配
    if let Some(basename) = Path::new(program).file_name() {
        if basename.to_string_lossy() == comm {
            return true;
        }
    }
    
    false
}

/// 匹配 exe 字段
fn matches_exe(program: &str, exe: &str) -> bool {
    // 完整路径匹配
    if program == exe {
        return true;
    }
    
    // basename 匹配
    if let Some(exe_basename) = Path::new(exe).file_name() {
        if let Some(prog_basename) = Path::new(program).file_name() {
            if exe_basename == prog_basename {
                return true;
            }
        }
        
        // 程序名直接匹配 exe 的 basename
        if exe_basename.to_string_lossy() == program {
            return true;
        }
    }
    
    false
}

/// 匹配脚本（-x 选项）
fn matches_script(program: &str, cmdline: &[String]) -> bool {
    if cmdline.len() < 2 {
        return false;
    }
    
    // 检查第一个参数是否是解释器
    let interpreter = &cmdline[0];
    if !is_interpreter(interpreter) {
        return false;
    }
    
    // 检查第二个参数（脚本路径）是否匹配
    let script_path = &cmdline[1];
    
    // 完整路径匹配
    if program == script_path {
        return true;
    }
    
    // basename 匹配
    if let Some(script_basename) = Path::new(script_path).file_name() {
        if let Some(prog_basename) = Path::new(program).file_name() {
            if script_basename == prog_basename {
                return true;
            }
        }
        
        if script_basename.to_string_lossy() == program {
            return true;
        }
    }
    
    false
}

/// 判断是否是解释器
fn is_interpreter(path: &str) -> bool {
    let interpreters = [
        "sh", "bash", "dash", "zsh", "ksh", "csh", "tcsh",
        "python", "python2", "python3",
        "perl", "ruby", "node", "php",
    ];
    
    if let Some(basename) = Path::new(path).file_name() {
        let basename_str = basename.to_string_lossy();
        return interpreters.iter().any(|&interp| basename_str == interp);
    }
    
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_matches_comm_exact() {
        assert!(matches_comm("systemd", "systemd"));
        assert!(!matches_comm("systemd", "bash"));
    }
    
    #[test]
    fn test_matches_comm_basename() {
        assert!(matches_comm("/usr/bin/bash", "bash"));
        assert!(matches_comm("/sbin/init", "init"));
    }
    
    #[test]
    fn test_matches_exe_exact() {
        assert!(matches_exe("/usr/bin/bash", "/usr/bin/bash"));
        assert!(!matches_exe("/usr/bin/bash", "/bin/sh"));
    }
    
    #[test]
    fn test_matches_exe_basename() {
        assert!(matches_exe("bash", "/usr/bin/bash"));
        assert!(matches_exe("/bin/bash", "/usr/bin/bash"));
    }
    
    #[test]
    fn test_is_interpreter() {
        assert!(is_interpreter("/bin/bash"));
        assert!(is_interpreter("/usr/bin/python3"));
        assert!(is_interpreter("bash"));
        assert!(is_interpreter("python"));
        assert!(!is_interpreter("/usr/bin/ls"));
        assert!(!is_interpreter("gcc"));
    }
    
    #[test]
    fn test_matches_script() {
        let cmdline = vec![
            "/bin/bash".to_string(),
            "/home/user/script.sh".to_string(),
        ];
        
        assert!(matches_script("/home/user/script.sh", &cmdline));
        assert!(matches_script("script.sh", &cmdline));
        assert!(!matches_script("other.sh", &cmdline));
    }
    
    #[test]
    fn test_matches_script_not_interpreter() {
        let cmdline = vec![
            "/usr/bin/ls".to_string(),
            "/home/user/file.txt".to_string(),
        ];
        
        // ls 不是解释器，所以不应该匹配
        assert!(!matches_script("file.txt", &cmdline));
    }
    
    #[test]
    fn test_matches_script_too_short() {
        let cmdline = vec!["/bin/bash".to_string()];
        
        // cmdline 太短，没有脚本参数
        assert!(!matches_script("script.sh", &cmdline));
    }
}